// SPDX-License-Identifier: MIT
//! Software renderer of the ScreenExpansionKit screens (320x170): a pixel canvas, Noto text, a few widgets, the
//! 3D model of the kit, and the demoscene help with its music. The look (frame, canvas, fonts) is shared with the other ZeroStack apps.

// The drawing helpers are shared, file for file, with the other ZeroStack apps: their long argument lists stay as they
// are there.
#![allow(clippy::too_many_arguments)]

pub mod canvas;
pub mod demo;
pub mod font;
pub mod i18n;
pub mod kit;
pub mod music;
pub mod style;
pub mod widgets;

pub use canvas::{Canvas, Rgb};
pub use font::Fonts;
pub use i18n::{tr, Lang, Str};

pub const SCREEN_W: i32 = 320;
pub const SCREEN_H: i32 = 170;
