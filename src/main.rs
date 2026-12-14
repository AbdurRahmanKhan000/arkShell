//! Start-up of the program: reads the options, prepares the console and
//! hands over to the shell.
#![allow(non_snake_case)]

use arkshell::integrity::{self, Seal};
use arkshell::shell::Session;
use arkshell::ui::{self, ConsoleIo};
use arkshell::{brand, config, platform, VERSION};
use std::process::ExitCode;

fn usage() -> String {
    format!(
        "{name} {VERSION} - {tagline}\n\n\
         Usage:\n  \
         {exe}                 Open the shell.\n  \
         {exe} -c \"<line>\"     Run one line and close.\n  \
         {exe} --no-banner     Open the shell without the welcome lines.\n  \
         {exe} --version       Show the version.\n  \
         {exe} --help          Show this text.\n",
        name = brand::NAME,
        tagline = brand::TAGLINE,
        exe = brand::EXE_NAME
    )
}

fn main() -> ExitCode {
    // An internal error is reported in one plain line, without file
    // paths or internal names.
    std::panic::set_hook(Box::new(|_| {
        eprintln!(
            "{} stopped because of an internal error. Nothing else was changed.",
            brand::NAME
        );
    }));
    // A stamped delivery copy checks its own fingerprint before
    // anything else runs. A copy built from source has no stamp and
    // runs normally.
    if integrity::check_own_file() == Seal::Changed {
        eprintln!(
            "{} cannot start: this copy of the program appears to have been changed. Please download a fresh copy.",
            brand::NAME
        );
        return ExitCode::from(4);
    }
    let mut one_line: Option<String> = None;
    let mut banner = true;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--version" | "-V" => {
                println!("{} {VERSION}", brand::NAME);
                return ExitCode::SUCCESS;
            }
            "--help" | "-h" | "/?" => {
                print!("{}", usage());
                return ExitCode::SUCCESS;
            }
            "--no-banner" => banner = false,
            "-c" | "/c" => match arguments.next() {
                Some(line) => one_line = Some(line),
                None => {
                    eprintln!("The -c option needs a line to run. See --help.");
                    return ExitCode::from(2);
                }
            },
            other => {
                eprintln!("Unknown option \"{other}\". See --help.");
                return ExitCode::from(2);
            }
        }
    }

    platform::setup_console(&ui::window_title());
    let folder = std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir());
    let mut io = ConsoleIo::new();
    let mut session = match Session::new(&mut io, config::default_data_dir(), folder) {
        Ok(session) => session,
        Err(problems) => {
            eprintln!(
                "{} cannot start: its command list is damaged.\n{problems}",
                brand::NAME
            );
            return ExitCode::from(3);
        }
    };
    session.attach_console(Box::new(platform::SystemConsole));
    match one_line {
        Some(line) => {
            session.execute_line(&line);
            ExitCode::from(session.last_exit_code.clamp(0, 255) as u8)
        }
        None => {
            if !banner {
                session.config.banner = false;
            }
            session.run();
            ExitCode::SUCCESS
        }
    }
}
