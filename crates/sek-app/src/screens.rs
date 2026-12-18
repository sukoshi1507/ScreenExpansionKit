// SPDX-License-Identifier: MIT
//! Drawing: the home screen and the help demo.

use crate::app::{App, Screen, ROWS, ROW_BOOT, ROW_FREE, ROW_MIRROR};
use sek_core::control::ServiceState;
use sek_ui::style::*;
use sek_ui::widgets::Painter;
use sek_ui::{demo, music, tr, Canvas, Fonts, Str, SCREEN_H, SCREEN_W};
use std::time::Instant;

fn hints(app: &App, items: &[(&str, Str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(k, s)| ((*k).to_owned(), tr(app.lang, *s).to_owned()))
        .collect()
}

pub fn render(c: &mut Canvas, f: &Fonts, app: &App, now: Instant) {
    c.fill_rect(0, 0, SCREEN_W, SCREEN_H, BACKGROUND);
    match app.screen {
        Screen::Help => {
            demo::draw(c, f, app.lang, app.demo_time(now), music::pcm());
            let mut p = Painter {
                canvas: c,
                fonts: f,
            };
            let h = hints(
                app,
                &[
                    ("Esc", Str::HintBack),
                    ("< >", Str::HintScene),
                    ("Tab", Str::HintLang),
                ],
            );
            p.footer(&h, None);
        }
        Screen::Home => home(c, f, app),
    }
}

fn home(c: &mut Canvas, f: &Fonts, app: &App) {
    let l = app.lang;
    let mut p = Painter {
        canvas: c,
        fonts: f,
    };
    p.frame();
    let (state, color, dot) = match app.status.state {
        _ if !app.status.installed => (tr(l, Str::NotInstalled), ERROR, ERROR),
        ServiceState::Active => (tr(l, Str::Running), OK, OK),
        ServiceState::Activating => (tr(l, Str::Starting), WARN, WARN),
        ServiceState::Inactive => (tr(l, Str::Stopped), DIM, DIM),
        ServiceState::Failed => (tr(l, Str::Failed), ERROR, ERROR),
        ServiceState::Unknown => (tr(l, Str::Unknown), WARN, WARN),
    };
    p.bar(tr(l, Str::Title), state, color, dot, None);
    let yes_no = |b: bool| tr(l, if b { Str::On } else { Str::Off });
    let rows: [(&str, String); ROWS] = [
        (tr(l, Str::Mirror), yes_no(app.running()).to_owned()),
        (tr(l, Str::OnBoot), yes_no(app.status.enabled).to_owned()),
        (tr(l, Str::FreePort), String::new()),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = CONTENT_TOP + 8 + i as i32 * ROW_H;
        let selected = i == app.row;
        if selected {
            p.rect(INSET + 4, y, INNER_W - 8, ROW_H - 2, SELECTED_ROW);
            p.cursor(INSET + 8, y + 3);
        }
        p.text(
            label,
            12,
            selected,
            if selected { TEXT } else { CREAM },
            INSET + 22,
            y + 2,
            None,
        );
        let on = value == tr(l, Str::On);
        let col = if on { OK } else { DIM };
        p.text_right(value, 12, true, col, INSET + 10, y + 2);
    }
    let note = match app.row {
        ROW_MIRROR | ROW_BOOT => tr(l, Str::Panel),
        ROW_FREE => tr(l, Str::Frees),
        _ => "",
    };
    p.paragraph(
        note,
        10,
        DIM,
        INSET + 10,
        CONTENT_TOP + 8 + ROWS as i32 * ROW_H + 8,
        INNER_W - 20,
        3,
    );
    let status = if app.running() {
        tr(l, Str::PortBusy)
    } else {
        tr(l, Str::PortFree)
    };
    p.text(
        status,
        10,
        false,
        if app.running() { WARN } else { OK },
        INSET + 10,
        FOOT_TOP - 16,
        Some(INNER_W - 20),
    );
    let h = hints(
        app,
        &[
            ("↑↓", Str::HintMove),
            ("Enter", Str::HintChange),
            ("H", Str::HintHelp),
            ("Esc", Str::HintQuit),
        ],
    );
    p.footer(&h, app.banner.as_ref().map(|(m, e)| (m.as_str(), *e)));
}
