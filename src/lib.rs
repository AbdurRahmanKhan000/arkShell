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
pub mod integrity;
pub mod platform;
pub mod registry;
pub mod risk;
pub mod runner;
pub mod shell;
pub mod template;
pub mod tools;
pub mod ui;
pub mod understand;

/// Version of the program, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
