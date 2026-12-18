//! Control of the mirror service (a systemd *user* unit) and of the EXT port.
//!
//! The app never touches SPI or GPIO itself: it only starts and stops the service, which owns the hardware.
//! Stopping the service frees the port: the panel goes to sleep, DC/RST become inputs and the 5 V rail is cut.

use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
};

pub const UNIT: &str = "screenexpansion.service";

/// The text of the unit. The store does not take user units inside a package, so the app writes it into the user's own
/// systemd directory the first time it finds it missing.
pub const UNIT_FILE: &str = include_str!("../../../packaging/screenexpansion.user.service");

/// `~/.config/systemd/user` (or under `$XDG_CONFIG_HOME`).
pub fn user_unit_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("systemd/user"))
}

/// Writes the unit into `dir` unless a file is already there (a manual install is left alone). True when written.
pub fn write_unit_if_missing(dir: &Path) -> io::Result<bool> {
    let file = dir.join(UNIT);
    if file.exists() {
        return Ok(false);
    }
    std::fs::create_dir_all(dir)?;
    std::fs::write(file, UNIT_FILE)?;
    Ok(true)
}

/// What `systemctl --user` returned.
#[derive(Clone, Debug, Default)]
pub struct Output {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs `systemctl --user <args>`; a trait so that the logic can be tested without systemd.
pub trait Runner {
    fn run(&self, args: &[&str]) -> io::Result<Output>;
}

pub struct Systemctl;

impl Runner for Systemctl {
    fn run(&self, args: &[&str]) -> io::Result<Output> {
        let out = Command::new("systemctl")
            .arg("--user")
            .args(args)
            .output()?;
        Ok(Output {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).trim().to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceState {
    Active,
    Activating,
    Inactive,
    Failed,
    /// systemd could not be asked, or answered something unexpected.
    Unknown,
}

pub fn parse_state(s: &str) -> ServiceState {
    match s.trim() {
        "active" | "reloading" => ServiceState::Active,
        "activating" => ServiceState::Activating,
        "inactive" | "deactivating" => ServiceState::Inactive,
        "failed" => ServiceState::Failed,
        _ => ServiceState::Unknown,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub state: ServiceState,
    /// Starts by itself when the session starts.
    pub enabled: bool,
    /// The unit file is installed.
    pub installed: bool,
}

pub struct Control<R: Runner = Systemctl> {
    runner: R,
}

impl Control {
    pub fn new() -> Self {
        Self { runner: Systemctl }
    }
}

impl Default for Control {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Runner> Control<R> {
    pub fn with(runner: R) -> Self {
        Self { runner }
    }

    /// Makes sure the unit exists: writes it into the user's systemd directory if it is missing, and has systemd
    /// read it again.
    pub fn ensure_unit(&self) -> Result<(), String> {
        if self.status().installed {
            return Ok(());
        }
        let dir = user_unit_dir().ok_or("no home directory")?;
        match write_unit_if_missing(&dir) {
            Ok(true) => self.act(&["daemon-reload"]),
            Ok(false) => Ok(()),
            Err(e) => Err(format!("cannot write the service unit: {e}")),
        }
    }

    pub fn status(&self) -> Status {
        let state = self
            .runner
            .run(&["is-active", UNIT])
            .map(|o| parse_state(&o.stdout))
            .unwrap_or(ServiceState::Unknown);
        // `is-enabled` prints enabled / disabled / not-found / static ...
        let enabled_text = self
            .runner
            .run(&["is-enabled", UNIT])
            .map(|o| o.stdout)
            .unwrap_or_default();
        Status {
            state,
            enabled: enabled_text == "enabled",
            installed: enabled_text != "not-found" && !enabled_text.is_empty(),
        }
    }

    fn act(&self, args: &[&str]) -> Result<(), String> {
        match self.runner.run(args) {
            Ok(o) if o.ok => Ok(()),
            Ok(o) => Err(if o.stderr.is_empty() {
                format!("systemctl {} failed", args[0])
            } else {
                o.stderr
            }),
            Err(e) => Err(format!("cannot run systemctl: {e}")),
        }
    }

    /// Start the mirror (the service switches the 5 V rail on itself).
    pub fn start(&self) -> Result<(), String> {
        self.act(&["start", UNIT])
    }

    /// Stop the mirror and free the EXT port: the service puts the panel to sleep, releases DC/RST and cuts the 5 V.
    pub fn release_port(&self) -> Result<(), String> {
        self.act(&["stop", UNIT])?;
        // Belt and braces: if something left the rail on (a crashed service), cut it. Not an error if it cannot.
        let _ = crate::power::set_ext_5v(false);
        Ok(())
    }

    pub fn set_enabled(&self, on: bool) -> Result<(), String> {
        self.act(&[if on { "enable" } else { "disable" }, UNIT])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        calls: RefCell<Vec<String>>,
        active: &'static str,
        enabled: &'static str,
        fail: bool,
    }

    impl Runner for Fake {
        fn run(&self, args: &[&str]) -> io::Result<Output> {
            self.calls.borrow_mut().push(args.join(" "));
            Ok(match args[0] {
                "is-active" => Output {
                    ok: self.active == "active",
                    stdout: self.active.into(),
                    stderr: String::new(),
                },
                "is-enabled" => Output {
                    ok: self.enabled == "enabled",
                    stdout: self.enabled.into(),
                    stderr: String::new(),
                },
                _ if self.fail => Output {
                    ok: false,
                    stdout: String::new(),
                    stderr: "Unit not found.".into(),
                },
                _ => Output {
                    ok: true,
                    ..Default::default()
                },
            })
        }
    }

    fn fake(active: &'static str, enabled: &'static str, fail: bool) -> Control<Fake> {
        Control::with(Fake {
            calls: RefCell::new(vec![]),
            active,
            enabled,
            fail,
        })
    }

    #[test]
    fn states_are_parsed() {
        assert_eq!(parse_state("active\n"), ServiceState::Active);
        assert_eq!(parse_state("inactive"), ServiceState::Inactive);
        assert_eq!(parse_state("failed"), ServiceState::Failed);
        assert_eq!(parse_state("activating"), ServiceState::Activating);
        assert_eq!(parse_state(""), ServiceState::Unknown);
    }

    #[test]
    fn status_reads_state_and_boot_flag() {
        let s = fake("active", "enabled", false).status();
        assert_eq!(
            s,
            Status {
                state: ServiceState::Active,
                enabled: true,
                installed: true
            }
        );
        let s = fake("inactive", "disabled", false).status();
        assert_eq!(
            s,
            Status {
                state: ServiceState::Inactive,
                enabled: false,
                installed: true
            }
        );
        let s = fake("inactive", "not-found", false).status();
        assert!(!s.installed && !s.enabled);
    }

    #[test]
    fn actions_call_the_right_commands_and_report_errors() {
        let c = fake("inactive", "disabled", false);
        c.start().unwrap();
        c.set_enabled(true).unwrap();
        c.set_enabled(false).unwrap();
        assert_eq!(
            *c.runner.calls.borrow(),
            [
                "start screenexpansion.service",
                "enable screenexpansion.service",
                "disable screenexpansion.service"
            ]
        );
        let err = fake("inactive", "disabled", true).start().unwrap_err();
        assert_eq!(err, "Unit not found.");
    }

    #[test]
    fn the_unit_is_written_once_and_a_manual_one_is_left_alone() {
        let dir = std::env::temp_dir().join(format!("sek-unit-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(write_unit_if_missing(&dir).unwrap());
        let text = std::fs::read_to_string(dir.join(UNIT)).unwrap();
        assert!(text.contains("ExecStart=/usr/bin/screenexpansion-service"));
        assert!(
            !write_unit_if_missing(&dir).unwrap(),
            "second call: already there"
        );
        std::fs::write(dir.join(UNIT), "manual").unwrap();
        assert!(!write_unit_if_missing(&dir).unwrap());
        assert_eq!(std::fs::read_to_string(dir.join(UNIT)).unwrap(), "manual");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
