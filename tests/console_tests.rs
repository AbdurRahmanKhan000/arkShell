//! The look of the console window: the shell keeps the font, the text size
//! and the code page it found, and changes them only through the font
//! commands. The window here is a pretend one; the real proof is a
//! Windows console.

use arkshell::config::Config;
use arkshell::console::testing::{consolas, raster, FakeConsole};
use arkshell::console::{ConsoleControl, ConsoleState, FontInfo, Host};
use arkshell::shell::Session;
use arkshell::tools::FakeTools;
use arkshell::ui::ScriptIo;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A pretend console the test can still reach after the shell owns it.
#[derive(Clone)]
struct Shared(Rc<RefCell<FakeConsole>>);

impl ConsoleControl for Shared {
    fn host(&self) -> Host {
        self.0.borrow().host()
    }
    fn state(&mut self) -> Option<ConsoleState> {
        self.0.borrow_mut().state()
    }
    fn set_font(&mut self, font: &FontInfo) {
        self.0.borrow_mut().set_font(font)
    }
    fn set_code_pages(&mut self, output: u32, input: u32) {
        self.0.borrow_mut().set_code_pages(output, input)
    }
    fn enable_colours(&mut self) {
        self.0.borrow_mut().enable_colours()
    }
    fn refit_window(&mut self) {
        self.0.borrow_mut().refit_window()
    }
}

fn temp_dir(name: &str) -> PathBuf {
    // Tests run side by side, so every call gets a folder of its own.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("console-{name}-{}-{number}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(&dir).unwrap()
}

/// Runs typed lines against a pretend console. `between` is called after
/// every line and plays the part of a program that meddles with the window.
fn play(
    console: FakeConsole,
    config: Option<Config>,
    lines: &[&str],
    mut between: impl FnMut(usize, &mut FakeConsole),
) -> (String, FakeConsole, Config) {
    let shared = Shared(Rc::new(RefCell::new(console)));
    let mut io = ScriptIo::new(&[]);
    let config = {
        let mut session = Session::new(&mut io, None, temp_dir("play")).unwrap();
        session.tools = Box::new(FakeTools::new());
        if let Some(config) = config {
            session.config = config;
        }
        session.attach_console(Box::new(shared.clone()));
        for (number, line) in lines.iter().enumerate() {
            between(number, &mut shared.0.borrow_mut());
            session.execute_line(line);
        }
        session.config.clone()
    };
    let console = Rc::try_unwrap(shared.0).ok().unwrap().into_inner();
    (io.output, console, config)
}

fn font(console: &FakeConsole) -> FontInfo {
    console.now.font.clone().unwrap()
}

#[test]
fn ordinary_commands_never_touch_the_font_or_the_code_page() {
    let lines = [
        "where am i",
        "help",
        "help all",
        "about",
        "theme forest",
        "clear",
        "cls",
        "dir",
        "ps: Get-Date",
        "explain delete",
        "history",
    ];
    let (_, console, _) = play(FakeConsole::classic(), None, &lines, |_, _| {});
    assert!(console.log.is_empty(), "{:?}", console.log);
    assert_eq!(font(&console), consolas(20));
    assert_eq!(console.now.output_code_page, 437);
}

#[test]
fn a_font_switched_by_a_program_is_back_before_the_next_prompt() {
    // The fault seen on Windows 10: a PowerShell command leaves the window
    // in a raster font. Every line here is followed by a look at the window.
    let lines = ["shared folders", "where am i", "clear", "help all"];
    let mut seen = Vec::new();
    let (_, console, _) = play(FakeConsole::classic(), None, &lines, |number, console| {
        seen.push(console.now.font.clone().unwrap());
        if number % 2 == 0 {
            console.now.font = Some(raster());
            console.now.output_code_page = 65001;
        }
    });
    // After each line that was run in a meddled window, the next line
    // already found the font from the start.
    assert!(seen.iter().all(|f| *f == consolas(20)), "{seen:?}");
    assert_eq!(font(&console), consolas(20));
    assert_eq!(console.now.output_code_page, 437);
    assert!(console.log.iter().any(|l| l == "refit"));
}

#[test]
fn chcp_typed_by_the_user_is_undone_with_an_explanation() {
    let (output, console, _) = play(
        FakeConsole::classic(),
        None,
        &["where am i", "chcp 65001"],
        |number, console| {
            // The second line is `chcp`, which changes the page while it runs;
            // the pretend tools cannot, so it is changed just before.
            if number == 1 {
                console.now.output_code_page = 65001;
                console.now.input_code_page = 65001;
            }
        },
    );
    assert_eq!(console.now.output_code_page, 437);
    assert_eq!(console.now.input_code_page, 437);
    assert!(
        output.contains("The code page of this window stays at 437"),
        "{output}"
    );
}

#[test]
fn the_font_commands_change_the_size_within_the_range() {
    let lines = [
        "font size 24",
        "bigger text",
        "smaller text",
        "smaller text",
        "set text size to 16",
        "font size 9",
        "font size 40",
        "font size huge",
    ];
    let mut sizes = Vec::new();
    let (output, console, _) = play(FakeConsole::classic(), None, &lines, |_, console| {
        sizes.push(console.now.font.as_ref().unwrap().height);
    });
    assert_eq!(sizes, [20, 24, 26, 24, 22, 16, 16, 16]);
    assert_eq!(font(&console).height, 16);
    assert_eq!(font(&console).face, "Consolas");
    assert!(
        output.contains("The font is now Consolas, size 24"),
        "{output}"
    );
    assert_eq!(output.matches("from 10 to 36").count(), 3, "{output}");
}

#[test]
fn bigger_and_smaller_stop_at_the_limits() {
    let mut console = FakeConsole::classic();
    console.now.font = Some(consolas(36));
    let (output, console, _) = play(console, None, &["bigger text"], |_, _| {});
    assert!(output.contains("the largest size is 36"), "{output}");
    assert_eq!(font(&console).height, 36);

    let mut console = FakeConsole::classic();
    console.now.font = Some(consolas(10));
    let (output, console, _) = play(console, None, &["smaller text"], |_, _| {});
    assert!(output.contains("the smallest size is 10"), "{output}");
    assert_eq!(font(&console).height, 10);
}

#[test]
fn the_font_can_be_named_and_a_missing_font_changes_nothing() {
    let lines = [
        "font name lucida console",
        "set font to Cascadia Mono",
        "use font Comic Sans MS",
        "font name a & calc",
    ];
    let mut faces = Vec::new();
    let (output, console, _) = play(FakeConsole::classic(), None, &lines, |_, console| {
        faces.push(console.now.font.as_ref().unwrap().face.clone());
    });
    assert_eq!(
        faces,
        [
            "Consolas",
            "Lucida Console",
            "Cascadia Mono",
            "Cascadia Mono"
        ]
    );
    assert_eq!(font(&console).face, "Cascadia Mono");
    assert_eq!(font(&console).height, 20);
    assert!(
        output.contains("cannot use a font named \"Comic Sans MS\""),
        "{output}"
    );
    assert!(output.contains("Nothing was changed"), "{output}");
    assert!(
        output.contains("Please give the name of a fixed-width font"),
        "{output}"
    );
}

#[test]
fn a_chosen_font_survives_a_meddling_program_and_reset_goes_back() {
    let lines = [
        "font size 26",
        "where am i",
        "font",
        "reset font",
        "reset font",
    ];
    let (output, console, _) = play(FakeConsole::classic(), None, &lines, |number, console| {
        if number == 1 {
            console.now.font = Some(raster());
        }
        if number == 2 {
            // The choice of the user came back, not the font from the start.
            assert_eq!(console.now.font.as_ref().unwrap().height, 26);
        }
    });
    assert!(
        output.contains("Font in this window: Consolas, size 26"),
        "{output}"
    );
    assert!(
        output.contains("At the start it was: Consolas, size 20"),
        "{output}"
    );
    assert!(
        output.contains("The font is back to Consolas, size 20"),
        "{output}"
    );
    assert!(
        output.contains("The font is already the one from the start"),
        "{output}"
    );
    assert_eq!(font(&console), consolas(20));
}

#[test]
fn a_raster_window_is_told_to_choose_a_font_first_and_reset_restores_it() {
    let mut console = FakeConsole::classic();
    console.now.font = Some(raster());
    let lines = [
        "font size 20",
        "font name consolas",
        "font size 22",
        "reset font",
    ];
    let (output, console, _) = play(console, None, &lines, |_, _| {});
    assert!(output.contains("uses a raster font"), "{output}");
    assert!(
        output.contains("The font is now Consolas, size 22"),
        "{output}"
    );
    assert_eq!(font(&console), raster());
}

#[test]
fn windows_terminal_and_a_session_without_a_window_get_a_plain_answer() {
    let mut console = FakeConsole::classic();
    console.host = Host::WindowsTerminal;
    let lines = [
        "font",
        "font size 20",
        "bigger text",
        "font name consolas",
        "reset font",
    ];
    let (output, console, _) = play(console, None, &lines, |_, _| {});
    assert_eq!(
        output.matches("This window is Windows Terminal").count(),
        5,
        "{output}"
    );
    assert!(console.log.is_empty(), "{:?}", console.log);

    let mut console = FakeConsole::classic();
    console.host = Host::None;
    let (output, console, _) = play(console, None, &["font", "font size 20"], |_, _| {});
    assert_eq!(
        output.matches("this session has none").count(),
        2,
        "{output}"
    );
    assert!(console.log.is_empty());
}

#[test]
fn the_font_is_remembered_only_when_keep_font_is_on() {
    // Off (the default): nothing is written to the settings.
    let (_, _, config) = play(FakeConsole::classic(), None, &["font size 24"], |_, _| {});
    assert_eq!(config, Config::default());

    // On: the choice is kept and reset forgets it.
    let lines = [
        "set keep_font to on",
        "font size 24",
        "font name lucida console",
    ];
    let (_, _, config) = play(FakeConsole::classic(), None, &lines, |_, _| {});
    assert!(config.keep_font);
    assert_eq!(config.font, "Lucida Console");
    assert_eq!(config.font_size, 24);

    let (_, console, after) = play(
        FakeConsole::classic(),
        Some(config.clone()),
        &["where am i"],
        |_, console| {
            // Applied at the start, before the first line.
            assert_eq!(console.now.font.as_ref().unwrap().face, "Lucida Console");
            assert_eq!(console.now.font.as_ref().unwrap().height, 24);
        },
    );
    assert_eq!(font(&console).height, 24);
    assert_eq!(after, config);

    let (_, console, after) = play(
        FakeConsole::classic(),
        Some(config),
        &["reset font"],
        |_, _| {},
    );
    assert_eq!(font(&console), consolas(20));
    assert!(after.font.is_empty() && after.font_size == 0);
}

#[test]
fn a_kept_font_that_is_gone_leaves_the_window_as_it_is() {
    let config = Config {
        keep_font: true,
        font: "Fira Code".to_string(),
        font_size: 18,
        ..Config::default()
    };
    let (_, console, _) = play(
        FakeConsole::classic(),
        Some(config),
        &["where am i"],
        |_, _| {},
    );
    assert_eq!(font(&console), consolas(20));
}

#[test]
fn a_typing_mistake_never_changes_the_font_without_asking() {
    // `changes = true`: a near miss is asked about, not run.
    let (_, console, _) = play(
        FakeConsole::classic(),
        None,
        &["biger text", "no", "reset fnot", "no"],
        |_, _| {},
    );
    assert!(console.log.is_empty(), "{:?}", console.log);
}
