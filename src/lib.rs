//! The library behind the shell. The program in `main.rs` is a thin start-up
//! layer; everything that can be tested lives here.

pub mod admin;
pub mod brand;
pub mod commands;
pub mod config;
pub mod console;
pub mod editor;
pub mod help;
pub mod history;
pub mod host;
pub mod integrity;
pub mod interface;
pub mod platform;
pub mod registry;
pub mod risk;
pub mod runner;
pub mod shell;
pub mod template;
pub mod term;
pub mod tools;
pub mod ui;
pub mod understand;
#[cfg(windows)]
pub mod window;

/// Version of the program, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
