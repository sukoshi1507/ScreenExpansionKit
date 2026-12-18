//! Core of ScreenExpansionKit: everything that talks to the hardware or can be tested without it.
//!
//! The external screen is a 320x240 SPI panel with an ILI9488-compatible controller, wired on the
//! CardputerZero EXT header (see NOTES.md at the root of the repository).

pub mod control;
pub mod fb;
pub mod mirror;
pub mod panel;
pub mod power;
