//! The product name lives here and nowhere else in the source code.
//!
//! To rename the product, change the constants below and the `name` entries
//! in `Cargo.toml` (`[package]` and `[[bin]]`). Messages, help text, command
//! lists and tests all read the name from this file.

/// Name shown in the window title, banner, prompt and messages.
pub const NAME: &str = "arkShell";
/// Short line shown next to the name.
pub const TAGLINE: &str = "easy commands for Windows";
/// File name of the program on Windows.
pub const EXE_NAME: &str = "arkShell.exe";
/// Folder name used for settings and history inside the user's AppData.
pub const DATA_DIR: &str = "arkShell";
/// Environment variable that can point settings and history to another folder.
pub const DATA_DIR_ENV: &str = "ARKSHELL_HOME";
/// Author shown in `about` and in the file properties.
pub const AUTHOR: &str = "Abdur Rahman Khan";
/// Placeholder used in the command lists wherever the product name appears.
pub const PLACEHOLDER: &str = "{app}";
