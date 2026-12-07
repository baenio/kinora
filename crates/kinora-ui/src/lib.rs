//! Shared interface for desktop and browser.
//!
//! One egui application, compiled twice: to a native binary with eframe/glow,
//! and to WebAssembly for the browser build.

pub mod app;
pub mod brand;
pub mod forms;
pub mod i18n;
pub mod library;
pub mod lucide;
pub mod platform;
pub mod theme;
pub mod views;
pub mod widgets;
pub mod window_frame;

pub use app::{KinoraApp, View};
pub use i18n::Language;
pub use library::Library;
pub use platform::{NamedText, Platform};
