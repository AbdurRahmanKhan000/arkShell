//! Start-up of the program: reads the options and opens either the
//! custom window (the normal way) or the console shell.
//!
//! The program is a window program, so double-clicking it opens its own
//! window with no console behind it. The console shell of earlier
//! versions is still there: `--console` asks for it, and it is also
//! used whenever input or output is piped or redirected, so scripts
//! behave exactly as before.
#![allow(non_snake_case)]
#![cfg_attr(windows, windows_subsystem = "windows")]

use arkshell::integrity::{self, Seal};
use arkshell::shell::Session;
use arkshell::ui::{self, ConsoleIo};
use arkshell::{brand, config, platform, VERSION};
use std::io::IsTerminal;
use std::process::ExitCode;

fn usage() -> String {
    format!(
        "{name} {VERSION} - {tagline}\n\n\
         Usage:\n  \
         {exe}                 Open the {name} window.\n  \
         {exe} --console       Open the shell in this console instead.\n  \
         {exe} --window        Open the window even when started from a script.\n  \
         {exe} -c \"<line>\"     Run one line and close.\n  \
         {exe} --no-banner     Open without the welcome lines.\n  \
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

    let mut one_line: Option<String> = None;
    let mut banner = true;
    let mut force_console = false;
    let mut force_window = false;
    let mut show_version = false;
    let mut show_help = false;
    let mut problem: Option<String> = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--version" | "-V" => show_version = true,
            "--help" | "-h" | "/?" => show_help = true,
            "--no-banner" => banner = false,
            "--console" => force_console = true,
            "--window" => force_window = true,
            "-c" | "/c" => match arguments.next() {
                Some(line) => one_line = Some(line),
                None => {
                    problem = Some("The -c option needs a line to run. See --help.".to_string())
                }
            },
            other => {
                problem = Some(format!("Unknown option \"{other}\". See --help."));
            }
        }
    }

    // Which face to show. The window is the normal way on Windows. The
    // console is used when asked for, for one-line runs, and whenever
    // input or output is a pipe or a file (scripts). A double-clicked
    // copy has no standard handles at all; that is the window too.
    let piped = platform::std_handles_present()
        && !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal());
    let window = cfg!(windows)
        && !force_console
        && one_line.is_none()
        && !show_version
        && !show_help
        && problem.is_none()
        && (force_window || !piped);

    // A stamped delivery copy checks its own fingerprint before
    // anything else runs. A copy built from source has no stamp and
    // runs normally.
    if integrity::check_own_file() == Seal::Changed {
        let text = format!(
            "{} cannot start: this copy of the program appears to have been changed. Please download a fresh copy.",
            brand::NAME
        );
        if window {
            platform::show_message(brand::NAME, &text);
        } else {
            platform::attach_console();
            eprintln!("{text}");
        }
        return ExitCode::from(4);
    }

    if let Some(problem) = problem {
        platform::attach_console();
        eprintln!("{problem}");
        return ExitCode::from(2);
    }
    if show_version {
        platform::attach_console();
        println!("{} {VERSION}", brand::NAME);
        return ExitCode::SUCCESS;
    }
    if show_help {
        platform::attach_console();
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    let folder = std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir());
    if window {
        #[cfg(windows)]
        {
            return ExitCode::from(arkshell::window::run(
                folder,
                config::default_data_dir(),
                banner,
            ));
        }
        #[cfg(not(windows))]
        unreachable!("the window is only chosen on Windows");
    }

    platform::attach_console();
    platform::setup_console(&ui::window_title());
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
