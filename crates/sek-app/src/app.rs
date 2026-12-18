// SPDX-License-Identifier: MIT
//! The state of the app and what its keys do.

use crate::input::Key;
use sek_core::control::{Control, ServiceState, Status};
use sek_ui::{demo, Lang};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Help,
}

/// The rows of the home screen.
pub const ROWS: usize = 3;
pub const ROW_MIRROR: usize = 0;
pub const ROW_BOOT: usize = 1;
pub const ROW_FREE: usize = 2;

const POLL: Duration = Duration::from_secs(2);
const BANNER_FOR: Duration = Duration::from_secs(4);

pub struct App {
    pub lang: Lang,
    pub screen: Screen,
    pub row: usize,
    pub status: Status,
    /// A message at the foot of the screen: (text, is an error).
    pub banner: Option<(String, bool)>,
    pub want_quit: bool,
    control: Control,
    dirty: bool,
    behind: bool,
    polled: Instant,
    banner_since: Instant,
    /// When the help demo started, and the point of the show it started at.
    demo: Option<(Instant, f32)>,
    /// Set when the help music must be (re)started at this offset, in seconds.
    pub music_at: Option<f32>,
    /// Set when the help left: the music stops.
    pub music_stop: bool,
}

impl App {
    pub fn new(lang: Option<Lang>, now: Instant) -> App {
        let control = Control::new();
        // A fresh install has no unit yet: write it (the store does not take user units inside a package).
        let unit_error = control.ensure_unit().err();
        let lang =
            lang.unwrap_or_else(|| Lang::from_code(&std::env::var("LANG").unwrap_or_default()));
        App {
            lang,
            screen: Screen::Home,
            row: 0,
            status: control.status(),
            banner: unit_error.map(|e| (e, true)),
            want_quit: false,
            control,
            dirty: true,
            behind: false,
            polled: now,
            banner_since: now,
            demo: None,
            music_at: None,
            music_stop: false,
        }
    }

    pub fn running(&self) -> bool {
        matches!(
            self.status.state,
            ServiceState::Active | ServiceState::Activating
        )
    }

    pub fn set_behind(&mut self, behind: bool) {
        self.behind = behind;
    }

    pub fn take_dirty(&mut self) -> bool {
        // The help is an animation: every turn of the loop draws it.
        std::mem::take(&mut self.dirty) || self.screen == Screen::Help
    }

    /// Something keeps the screen awake: the help plays.
    pub fn keeps_awake(&self) -> bool {
        self.screen == Screen::Help && !self.behind
    }

    pub fn tick(&mut self, now: Instant) {
        if now.duration_since(self.polled) >= POLL && self.screen == Screen::Home {
            self.polled = now;
            let s = self.control.status();
            if s != self.status {
                self.status = s;
                self.dirty = true;
            }
        }
        if self.banner.is_some() && now.duration_since(self.banner_since) > BANNER_FOR {
            self.banner = None;
            self.dirty = true;
        }
    }

    /// Where the help demo is, in seconds of the show.
    pub fn demo_time(&self, now: Instant) -> f32 {
        self.demo.map_or(0.0, |(since, from)| {
            from + now.duration_since(since).as_secs_f32()
        })
    }

    pub fn set_demo_time(&mut self, t: f32, now: Instant) {
        self.demo = Some((now, t));
    }

    pub fn open_help(&mut self, now: Instant, at: f32) {
        self.screen = Screen::Help;
        self.set_demo_time(at, now);
        self.music_at = Some(at);
        self.dirty = true;
    }

    fn close_help(&mut self) {
        self.screen = Screen::Home;
        self.demo = None;
        self.music_stop = true;
        self.dirty = true;
    }

    fn say(&mut self, now: Instant, msg: String, is_error: bool) {
        self.banner = Some((msg, is_error));
        self.banner_since = now;
        self.dirty = true;
    }

    fn refresh(&mut self, now: Instant) {
        self.status = self.control.status();
        self.polled = now;
        self.dirty = true;
    }

    pub fn on_key(&mut self, key: Key, now: Instant) {
        let key = match key {
            Key::Char(c) => match c.to_ascii_lowercase() {
                'z' => Key::Left,
                'c' => Key::Right,
                'f' => Key::Up,
                'x' => Key::Down,
                'h' | '?' => Key::Help,
                'l' => Key::Tab,
                _ => key,
            },
            k => k,
        };
        self.dirty = true;
        match self.screen {
            Screen::Help => self.on_help_key(key, now),
            Screen::Home => self.on_home_key(key, now),
        }
    }

    fn on_help_key(&mut self, key: Key, now: Instant) {
        match key {
            Key::Esc | Key::Backspace | Key::Help | Key::F1 => self.close_help(),
            Key::Right | Key::Down | Key::Enter => {
                let t = demo::jump(self.demo_time(now), 1);
                self.open_help(now, t);
            }
            Key::Left | Key::Up => {
                let t = demo::jump(self.demo_time(now), -1);
                self.open_help(now, t);
            }
            Key::Tab => self.lang = self.lang.next(),
            _ => {}
        }
    }

    fn on_home_key(&mut self, key: Key, now: Instant) {
        match key {
            Key::Esc => self.want_quit = true,
            Key::Up => self.row = (self.row + ROWS - 1) % ROWS,
            Key::Down => self.row = (self.row + 1) % ROWS,
            Key::Help | Key::F1 => self.open_help(now, 0.0),
            Key::Tab => self.lang = self.lang.next(),
            Key::Enter | Key::Left | Key::Right => self.activate(now),
            _ => {}
        }
    }

    fn activate(&mut self, now: Instant) {
        let result = match self.row {
            ROW_MIRROR if self.running() => self.control.release_port().map(|()| "off"),
            ROW_MIRROR => self.control.start().map(|()| "on"),
            ROW_BOOT => self
                .control
                .set_enabled(!self.status.enabled)
                .map(|()| "boot"),
            _ => self.control.release_port().map(|()| "freed"),
        };
        self.refresh(now);
        match result {
            Ok("freed") => {
                let m = sek_ui::tr(self.lang, sek_ui::Str::PortFreed).to_owned();
                self.say(now, m, false);
            }
            Ok(_) => {}
            Err(e) => {
                let m = format!("{}: {e}", sek_ui::tr(self.lang, sek_ui::Str::ErrorPrefix));
                self.say(now, m, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(Some(Lang::En), Instant::now())
    }

    #[test]
    fn the_rows_wrap_around() {
        let mut a = app();
        let now = Instant::now();
        a.on_key(Key::Up, now);
        assert_eq!(a.row, ROWS - 1);
        a.on_key(Key::Down, now);
        assert_eq!(a.row, 0);
    }

    #[test]
    fn z_c_f_x_are_the_arrows() {
        let mut a = app();
        let now = Instant::now();
        a.on_key(Key::Char('x'), now);
        assert_eq!(a.row, 1);
        a.on_key(Key::Char('F'), now);
        assert_eq!(a.row, 0);
    }

    #[test]
    fn the_help_opens_plays_music_and_closes_with_esc() {
        let mut a = app();
        let now = Instant::now();
        a.on_key(Key::Help, now);
        assert_eq!((a.screen, a.music_at), (Screen::Help, Some(0.0)));
        a.on_key(Key::Esc, now);
        assert_eq!(a.screen, Screen::Home);
        assert!(a.music_stop);
        assert!(!a.want_quit, "Esc in the help only closes it");
    }

    #[test]
    fn right_in_the_help_goes_to_the_next_scene() {
        let mut a = app();
        let now = Instant::now();
        a.open_help(now, 0.0);
        a.on_key(Key::Right, now);
        assert_eq!(demo::scene_at(a.demo_time(now)).0, 1);
    }
}
