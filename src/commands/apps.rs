//! Apps: see what is installed, and find, install, update or remove apps
//! with the Windows package manager (winget).

use super::Handler;
use crate::shell::{CmdResult, Session};
use crate::tools::{clean_line, parse_reg, safe_in_quotes, RegKey, ToolError, ToolOutput};
use crate::ui::{self, Style};
use crate::understand::Args;

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "apps.installed-apps",
        run: installed_apps,
        preview: None,
    },
    Handler {
        id: "apps.search-apps",
        run: search_apps,
        preview: None,
    },
    Handler {
        id: "apps.app-info",
        run: app_info,
        preview: None,
    },
    Handler {
        id: "apps.install-app",
        run: install_app,
        preview: Some(install_app_preview),
    },
    Handler {
        id: "apps.uninstall-app",
        run: uninstall_app,
        preview: Some(uninstall_app_preview),
    },
    Handler {
        id: "apps.update-app",
        run: update_app,
        preview: Some(update_app_preview),
    },
    Handler {
        id: "apps.update-all-apps",
        run: update_all_apps,
        preview: Some(update_all_apps_preview),
    },
    Handler {
        id: "apps.default-apps",
        run: default_apps,
        preview: None,
    },
];

pub const WINGET_MISSING: &str = "This command uses the Windows package manager (winget), which is not available on this PC. It comes with \"App Installer\" from the Microsoft Store and needs Windows 10 version 1809 or newer.";
pub const CATALOGUE_UNREACHABLE: &str =
    "The app catalogue could not be reached. Check the internet connection and try again.";
/// How many results a list shows before it says how many more there are.
const LIST_LIMIT: usize = 15;

fn tool_text(error: ToolError) -> String {
    match error {
        ToolError::Missing => WINGET_MISSING.to_string(),
        other => other.to_string(),
    }
}

/// Runs winget quietly. `--disable-interactivity` keeps progress spinners
/// and questions out of the text that is read.
fn winget(s: &mut Session, tail: &str) -> Result<ToolOutput, String> {
    s.tools
        .capture("winget", &format!("{tail} --disable-interactivity"))
        .map_err(tool_text)
}

/// One row of a winget table.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Package {
    pub name: String,
    pub id: String,
    pub version: String,
    /// The newer version, in the table of `winget upgrade`.
    pub available: String,
    pub source: String,
}

/// Reads a table printed by `winget search`, `winget list` or `winget
/// upgrade`. The columns are found from the positions of the titles in
/// the header line (the line above the row of dashes), never from the
/// titles' wording, which is translated on non-English Windows. The
/// columns are: name, id, version, then `available` when there are five
/// or more, and the source last.
pub fn parse_winget_table(text: &str, has_available: bool) -> Vec<Package> {
    let lines: Vec<&str> = text.lines().map(clean_line).collect();
    let Some(rule) = lines
        .iter()
        .position(|l| l.len() >= 10 && l.chars().all(|c| c == '-'))
    else {
        return Vec::new();
    };
    if rule == 0 {
        return Vec::new();
    }
    let header: Vec<char> = lines[rule - 1].chars().collect();
    // A column starts where a title begins after a space.
    let starts: Vec<usize> = (0..header.len())
        .filter(|&i| header[i] != ' ' && (i == 0 || header[i - 1] == ' '))
        .collect();
    if starts.len() < 3 {
        return Vec::new();
    }
    let mut packages = Vec::new();
    for line in &lines[rule + 1..] {
        let chars: Vec<char> = line.chars().collect();
        if chars.is_empty() {
            continue;
        }
        let cell = |column: usize| -> String {
            let Some(&from) = starts.get(column) else {
                return String::new();
            };
            let to = starts.get(column + 1).copied().unwrap_or(chars.len());
            if from >= chars.len() {
                return String::new();
            }
            chars[from..to.min(chars.len())]
                .iter()
                .collect::<String>()
                .trim()
                .to_string()
        };
        // A row has text under the name and id titles and a space before
        // the id column. Summary lines such as "3 upgrades available." do not.
        let id = cell(1);
        let aligned = starts[1] <= chars.len() && starts[1] > 0 && chars[starts[1] - 1] == ' ';
        if id.is_empty() || id.contains(' ') || !aligned {
            continue;
        }
        let last = starts.len() - 1;
        let mut package = Package {
            name: cell(0),
            id,
            version: cell(2),
            ..Package::default()
        };
        if has_available && starts.len() >= 4 {
            package.available = cell(3);
        }
        if last >= 3 {
            package.source = cell(last);
        }
        packages.push(package);
    }
    packages
}

/// The packages a typed name can mean: the one whose id or name is
/// exactly that, otherwise every row.
pub fn narrow<'a>(packages: &'a [Package], typed: &str) -> Vec<&'a Package> {
    let exact: Vec<&Package> = packages
        .iter()
        .filter(|p| p.id.eq_ignore_ascii_case(typed) || p.name.eq_ignore_ascii_case(typed))
        .collect();
    if exact.len() == 1 {
        exact
    } else {
        packages.iter().collect()
    }
}

fn describe(package: &Package) -> String {
    let mut text = format!("{} - {}", package.name, package.id);
    if !package.version.is_empty() {
        text.push_str(&format!(" - version {}", package.version));
    }
    if !package.source.is_empty() {
        text.push_str(&format!(" - source: {}", package.source));
    }
    text
}

fn typed_name(args: &Args) -> Result<String, String> {
    let name = args
        .get("name")
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    if !safe_in_quotes(&name) {
        return Err("Please give the name of an app.".to_string());
    }
    Ok(name)
}

fn show_packages(s: &mut Session, packages: &[&Package], numbered: bool) {
    s.blank();
    for (number, package) in packages.iter().take(LIST_LIMIT).enumerate() {
        let lead = if numbered {
            format!("{}. ", ui::fit_right(&(number + 1).to_string(), 2))
        } else {
            String::new()
        };
        let version = if package.available.is_empty() {
            package.version.clone()
        } else {
            format!("{} -> {}", package.version, package.available)
        };
        s.say(&format!(
            "{lead}{}  {}  {version}",
            ui::fit(&package.name, 34),
            ui::fit(&package.id, 34)
        ));
    }
    if packages.len() > LIST_LIMIT {
        s.say_styled(
            Style::Dim,
            &format!(
                "... and {} more. Type a longer name to narrow the list.",
                packages.len() - LIST_LIMIT
            ),
        );
    }
}

/// Asks the user which of several packages is meant. Never picks one
/// silently: a similar name from another publisher is the real danger.
fn choose(s: &mut Session, typed: &str, found: Vec<&Package>) -> Result<Package, String> {
    if let [only] = found.as_slice() {
        return Ok((*only).clone());
    }
    s.say(&format!(
        "Several apps match \"{typed}\". Type the number of the one you mean, or press Enter to cancel."
    ));
    show_packages(s, &found, true);
    s.io.write("  Number: ");
    let picked =
        s.io.read_line()
            .and_then(|reply| reply.trim().parse::<usize>().ok())
            .and_then(|n| n.checked_sub(1))
            .filter(|i| *i < LIST_LIMIT)
            .and_then(|i| found.get(i).copied());
    picked
        .cloned()
        .ok_or_else(|| "Cancelled. Nothing was changed.".to_string())
}

// ---------- installed apps ----------

const UNINSTALL_KEYS: &[&str] = &[
    "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
];

/// The apps in the uninstall entries of the Registry, as `(name, version,
/// publisher)`. Parts of Windows and of other apps are left out, as in
/// Settings > Apps.
pub fn installed_from(keys: &[RegKey]) -> Vec<(String, String, String)> {
    let mut apps: Vec<(String, String, String)> = keys
        .iter()
        .filter(|k| k.get("SystemComponent").and_then(crate::tools::reg_number) != Some(1))
        .filter(|k| k.get("ParentKeyName").is_none_or(str::is_empty))
        .filter_map(|k| {
            let name = k.get("DisplayName")?.trim();
            (!name.is_empty()).then(|| {
                (
                    name.to_string(),
                    k.get("DisplayVersion").unwrap_or("").trim().to_string(),
                    k.get("Publisher").unwrap_or("").trim().to_string(),
                )
            })
        })
        .collect();
    apps.sort_by_key(|(name, version, _)| (name.to_lowercase(), version.clone()));
    apps.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    apps
}

fn installed_apps(s: &mut Session, args: &Args) -> CmdResult {
    let mut keys = Vec::new();
    for path in UNINSTALL_KEYS {
        let output = s
            .tools
            .capture("reg", &format!("query \"{path}\" /s"))
            .map_err(|e| e.to_string())?;
        keys.extend(parse_reg(&output.text));
    }
    let all = installed_from(&keys);
    let filter = args
        .get("name")
        .map(|n| n.trim().trim_matches('"').to_lowercase());
    let shown: Vec<&(String, String, String)> = all
        .iter()
        .filter(|(name, _, _)| {
            filter
                .as_ref()
                .is_none_or(|f| name.to_lowercase().contains(f))
        })
        .collect();
    if shown.is_empty() {
        return Err(match args.get("name") {
            Some(name) => format!(
                "No installed app has \"{}\" in its name. Apps from the Microsoft Store are not in this list.",
                name.trim().trim_matches('"')
            ),
            None => "Windows did not report any installed app.".to_string(),
        });
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{}  {}  Publisher",
            ui::fit("Name", 44),
            ui::fit("Version", 18)
        ),
    );
    for (name, version, publisher) in &shown {
        s.say(&format!(
            "{}  {}  {publisher}",
            ui::fit(name, 44),
            ui::fit(version, 18)
        ));
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{} Apps from the Microsoft Store are not in this list.",
            ui::plural(shown.len() as u64, "app.", "apps.")
        ),
    );
    Ok(())
}

// ---------- winget ----------

/// Searches the catalogue. No table in the answer means no match, or no
/// connection when winget ended with an error.
fn catalogue(s: &mut Session, name: &str) -> Result<Vec<Package>, String> {
    let output = winget(s, &format!("search \"{name}\""))?;
    let packages = parse_winget_table(&output.text, false);
    if packages.is_empty() {
        let lower = output.text.to_lowercase();
        if output.code != 0 && (lower.contains("0x8") || lower.contains("source")) {
            return Err(CATALOGUE_UNREACHABLE.to_string());
        }
        return Err(format!(
            "No app named \"{name}\" was found. Try search apps with a shorter name."
        ));
    }
    Ok(packages)
}

fn installed_matching(s: &mut Session, name: &str) -> Result<Vec<Package>, String> {
    let output = winget(s, &format!("list \"{name}\""))?;
    Ok(parse_winget_table(&output.text, false))
}

fn upgradable(s: &mut Session) -> Result<Vec<Package>, String> {
    let output = winget(s, "upgrade")?;
    Ok(parse_winget_table(&output.text, true)
        .into_iter()
        .filter(|p| !p.available.is_empty())
        .collect())
}

fn search_apps(s: &mut Session, args: &Args) -> CmdResult {
    let name = typed_name(args)?;
    let packages = catalogue(s, &name)?;
    show_packages(s, &packages.iter().collect::<Vec<_>>(), false);
    s.blank();
    s.say_styled(
        Style::Dim,
        "To see more about one, type: app info <id>. To install it, type: install app <id>",
    );
    Ok(())
}

fn app_info(s: &mut Session, args: &Args) -> CmdResult {
    let name = typed_name(args)?;
    let folder = s.folder.clone();
    let code = s
        .tools
        .stream("winget", &format!("show \"{name}\""), &folder)
        .map_err(tool_text)?;
    s.last_exit_code = code;
    Ok(())
}

fn install_app_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let name = typed_name(args)?;
    let packages = catalogue(s, &name)?;
    let package = choose(s, &name, narrow(&packages, &name))?;
    let installed = winget(s, &format!("list --id \"{}\" --exact", package.id))?;
    if let Some(found) = parse_winget_table(&installed.text, false).first() {
        return Err(format!(
            "{} is already installed (version {}). To update it, type: update app {}",
            package.name, found.version, package.id
        ));
    }
    let detail = format!(
        "{}. winget shows the download and may ask you to accept the app's terms.",
        describe(&package)
    );
    s.picked = Some(package.id);
    Ok(Some(detail))
}

/// Runs a winget action on the picked package, in the console so the
/// download and any question of winget are seen.
fn act(s: &mut Session, verb: &str, done: &str) -> CmdResult {
    let Some(id) = s.picked.clone() else {
        return Err("The app could not be found again. Nothing was changed.".to_string());
    };
    let folder = s.folder.clone();
    let code = s
        .tools
        .stream("winget", &format!("{verb} --id \"{id}\" --exact"), &folder)
        .map_err(tool_text)?;
    s.last_exit_code = code;
    if code != 0 {
        return Err(format!(
            "winget did not finish (code {code}). Its own message is shown above."
        ));
    }
    s.say_styled(Style::Good, &format!("{id} {done}"));
    Ok(())
}

fn install_app(s: &mut Session, _args: &Args) -> CmdResult {
    act(s, "install", "was installed.")
}

fn uninstall_app_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let name = typed_name(args)?;
    let packages = installed_matching(s, &name)?;
    if packages.is_empty() {
        return Err(format!(
            "No installed app matches \"{name}\". Type installed apps to see the names."
        ));
    }
    let package = choose(s, &name, narrow(&packages, &name))?;
    let detail = format!(
        "{}. The app's own uninstaller may open.",
        describe(&package)
    );
    s.picked = Some(package.id);
    Ok(Some(detail))
}

fn uninstall_app(s: &mut Session, _args: &Args) -> CmdResult {
    act(s, "uninstall", "was removed.")
}

fn update_app_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let name = typed_name(args)?;
    let lower = name.to_lowercase();
    let newer: Vec<Package> = upgradable(s)?
        .into_iter()
        .filter(|p| p.name.to_lowercase().contains(&lower) || p.id.to_lowercase().contains(&lower))
        .collect();
    if newer.is_empty() {
        return Err(if installed_matching(s, &name)?.is_empty() {
            format!("No installed app matches \"{name}\". Type installed apps to see the names.")
        } else {
            format!("{name} is already up to date.")
        });
    }
    let package = choose(s, &name, narrow(&newer, &name))?;
    let detail = format!(
        "{} - {}: version {} is replaced by {}.",
        package.name, package.id, package.version, package.available
    );
    s.picked = Some(package.id);
    Ok(Some(detail))
}

fn update_app(s: &mut Session, _args: &Args) -> CmdResult {
    act(s, "upgrade", "was updated.")
}

fn update_all_apps_preview(s: &mut Session, _args: &Args) -> Result<Option<String>, String> {
    let newer = upgradable(s)?;
    if newer.is_empty() {
        return Err("All apps are up to date.".to_string());
    }
    let names: Vec<&str> = newer.iter().take(8).map(|p| p.name.as_str()).collect();
    let more = if newer.len() > names.len() {
        format!(" and {} more", newer.len() - names.len())
    } else {
        String::new()
    };
    Ok(Some(format!(
        "{}: {}{more}. Save your work first; apps being updated are closed.",
        ui::plural(
            newer.len() as u64,
            "app has a newer version",
            "apps have a newer version"
        ),
        names.join(", ")
    )))
}

fn update_all_apps(s: &mut Session, _args: &Args) -> CmdResult {
    let folder = s.folder.clone();
    let code = s
        .tools
        .stream("winget", "upgrade --all", &folder)
        .map_err(tool_text)?;
    s.last_exit_code = code;
    if code != 0 {
        return Err(format!(
            "winget did not update every app (code {code}). Its own messages are shown above."
        ));
    }
    s.say_styled(Style::Good, "The apps were updated.");
    Ok(())
}

fn default_apps(s: &mut Session, _args: &Args) -> CmdResult {
    let output = s
        .tools
        .capture("cmd.exe", "/d /c start ms-settings:defaultapps")
        .map_err(|e| e.to_string())?;
    if output.code != 0 {
        return Err("The Settings page could not be opened on this PC.".to_string());
    }
    s.say("The Default apps page of Windows Settings was opened. Windows lets only you change a default app, there.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH: &str = "   - \r   \\ \r                                                                                                                        \rName                 Id                    Version Match        Source\r\n-----------------------------------------------------------------------\r\nVLC media player     VideoLAN.VLC          3.0.21               winget\r\nVLC UWP              9NBLGGH4VVNH          Unknown              msstore\r\nVLC media player ni… VideoLAN.VLC.Nightly  4.0.0   Tag: vlc     winget\r\n";

    #[test]
    fn a_search_table_is_read_by_column_position() {
        let packages = parse_winget_table(SEARCH, false);
        assert_eq!(packages.len(), 3);
        assert_eq!(
            packages[0],
            Package {
                name: "VLC media player".to_string(),
                id: "VideoLAN.VLC".to_string(),
                version: "3.0.21".to_string(),
                available: String::new(),
                source: "winget".to_string()
            }
        );
        assert_eq!(packages[1].id, "9NBLGGH4VVNH");
        assert_eq!(packages[1].source, "msstore");
        // A name winget cut short keeps its mark; the id is whole.
        assert_eq!(packages[2].name, "VLC media player ni…");
        assert_eq!(packages[2].id, "VideoLAN.VLC.Nightly");
        assert_eq!(packages[2].version, "4.0.0");
        assert!(parse_winget_table("No package found matching input criteria.", false).is_empty());
        assert!(parse_winget_table("", false).is_empty());
    }

    const UPGRADE_GERMAN: &str = "Name                    ID                 Version    Verfügbar  Quelle\r\n------------------------------------------------------------------------\r\nGit                     Git.Git            2.44.0     2.47.1     winget\r\nMozilla Firefox (x64 d… Mozilla.Firefox.de 131.0      133.0.3    winget\r\n2 Aktualisierungen verfügbar.\r\n";

    #[test]
    fn a_translated_upgrade_table_is_read_and_its_summary_line_skipped() {
        let packages = parse_winget_table(UPGRADE_GERMAN, true);
        assert_eq!(packages.len(), 2, "{packages:?}");
        assert_eq!(packages[0].name, "Git");
        assert_eq!(packages[0].version, "2.44.0");
        assert_eq!(packages[0].available, "2.47.1");
        assert_eq!(packages[0].source, "winget");
        assert_eq!(packages[1].id, "Mozilla.Firefox.de");
        assert_eq!(packages[1].available, "133.0.3");
    }

    #[test]
    fn a_list_table_without_a_source_column_still_gives_names_and_ids() {
        let text = "Name      Id                         Version\r\n----------------------------------------------\r\n7-Zip     7zip.7zip                  24.08\r\nOld Tool  ARP\\Machine\\X64\\OldTool    1.0\r\n";
        let packages = parse_winget_table(text, false);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].id, "7zip.7zip");
        assert_eq!(packages[0].version, "24.08");
        assert_eq!(packages[0].source, "");
        assert_eq!(packages[1].id, "ARP\\Machine\\X64\\OldTool");
    }

    #[test]
    fn only_an_exact_name_or_id_narrows_the_choice_to_one() {
        let packages = parse_winget_table(SEARCH, false);
        assert_eq!(narrow(&packages, "videolan.vlc").len(), 1);
        assert_eq!(narrow(&packages, "VLC UWP")[0].id, "9NBLGGH4VVNH");
        // "vlc" matches no row exactly, so every row is offered.
        assert_eq!(narrow(&packages, "vlc").len(), 3);
    }

    #[test]
    fn installed_apps_leave_out_parts_of_windows_and_repeat_entries() {
        let text = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\7-Zip\r\n    DisplayName    REG_SZ    7-Zip 24.08 (x64)\r\n    DisplayVersion    REG_SZ    24.08\r\n    Publisher    REG_SZ    Igor Pavlov\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{AAA}\r\n    DisplayName    REG_SZ    Hidden Runtime\r\n    SystemComponent    REG_DWORD    0x1\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{BBB}\r\n    DisplayName    REG_SZ    Office Update\r\n    ParentKeyName    REG_SZ    Office16\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\NoName\r\n    DisplayVersion    REG_SZ    1.0\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Git_is1\r\n    DisplayName    REG_SZ    Git\r\n    DisplayVersion    REG_SZ    2.47.1\r\n\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Git_is1\r\n    DisplayName    REG_SZ    Git\r\n    DisplayVersion    REG_SZ    2.47.1\r\n";
        let apps = installed_from(&parse_reg(text));
        assert_eq!(
            apps,
            [
                (
                    "7-Zip 24.08 (x64)".to_string(),
                    "24.08".to_string(),
                    "Igor Pavlov".to_string()
                ),
                ("Git".to_string(), "2.47.1".to_string(), String::new()),
            ]
        );
    }
}
