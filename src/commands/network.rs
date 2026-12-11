//! Network: addresses, Wi-Fi, connection tests and ports.
//!
//! The facts come from Windows' own tools (`ipconfig`, `netsh`, `ping`,
//! `tracert`). Their output is read by the small functions in this file,
//! which are tested with saved samples.

use super::processes::parse_port;
use super::{parse_count, Handler};
use crate::platform::{self, ProcessInfo};
use crate::shell::{CmdResult, Session};
use crate::tools::{clean_line, safe_in_quotes, ToolError, ToolOutput};
use crate::ui::{self, Style};
use crate::understand::Args;
use std::net::{IpAddr, ToSocketAddrs};

pub const HANDLERS: &[Handler] = &[
    Handler {
        id: "network.my-ip",
        run: my_ip,
        preview: None,
    },
    Handler {
        id: "network.public-ip",
        run: public_ip,
        preview: None,
    },
    Handler {
        id: "network.wifi-list",
        run: wifi_list,
        preview: None,
    },
    Handler {
        id: "network.wifi-saved",
        run: wifi_saved,
        preview: None,
    },
    Handler {
        id: "network.wifi-password",
        run: wifi_password,
        preview: Some(wifi_password_preview),
    },
    Handler {
        id: "network.wifi-connect",
        run: wifi_connect,
        preview: None,
    },
    Handler {
        id: "network.wifi-disconnect",
        run: wifi_disconnect,
        preview: None,
    },
    Handler {
        id: "network.wifi-forget",
        run: wifi_forget,
        preview: Some(wifi_forget_preview),
    },
    Handler {
        id: "network.ping",
        run: ping,
        preview: None,
    },
    Handler {
        id: "network.internet-check",
        run: internet_check,
        preview: None,
    },
    Handler {
        id: "network.trace-route",
        run: trace_route,
        preview: None,
    },
    Handler {
        id: "network.dns-lookup",
        run: dns_lookup,
        preview: None,
    },
    Handler {
        id: "network.flush-dns",
        run: flush_dns,
        preview: Some(flush_dns_preview),
    },
    Handler {
        id: "network.open-ports",
        run: open_ports,
        preview: None,
    },
    Handler {
        id: "network.who-uses-port",
        run: who_uses_port,
        preview: None,
    },
    Handler {
        id: "network.network-adapters",
        run: network_adapters,
        preview: None,
    },
    Handler {
        id: "network.mac-address",
        run: mac_address,
        preview: None,
    },
    Handler {
        id: "network.network-reset",
        run: network_reset,
        preview: Some(network_reset_preview),
    },
];

/// The public address service. `public ip` is the only command that asks
/// an internet service for information by itself.
pub const PUBLIC_IP_SERVICE: &str = "https://api.ipify.org";
/// The public address pinged by `internet check`.
pub const PUBLIC_TEST_ADDRESS: &str = "1.1.1.1";
/// The name looked up by `internet check`.
pub const PUBLIC_TEST_NAME: &str = "www.microsoft.com";

pub const NO_WIFI_ADAPTER: &str =
    "This PC has no Wi-Fi adapter, so Wi-Fi commands are not available here.";
pub const WIFI_SERVICE_OFF: &str =
    "The Windows Wi-Fi service is switched off. Start the service \"WLAN AutoConfig\" and try again.";
pub const WIFI_NEEDS_LOCATION: &str = "Windows needs Location turned on to list Wi-Fi networks. Open Settings > Privacy & security > Location, turn it on, and try again.";
pub const NOT_ON_WIFI: &str = "You are not connected to Wi-Fi. Type: wifi password <network name>";
pub const NO_INTERNET_ANSWER: &str =
    "No answer from the internet. Type internet check to see where the connection stops.";

fn tool_text(error: ToolError) -> String {
    error.to_string()
}

fn capture(s: &mut Session, program: &str, tail: &str) -> Result<ToolOutput, String> {
    s.tools.capture(program, tail).map_err(tool_text)
}

// ---------- ipconfig ----------

/// One part of the `ipconfig` output: a title and its `label : value` lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Block {
    pub title: String,
    /// A value can continue on the next lines (several DNS servers).
    pub lines: Vec<(String, Vec<String>)>,
}

/// Reads `ipconfig` or `ipconfig /all`. Titles start at the left edge;
/// details are indented as `Label . . . . : value`.
pub fn parse_ipconfig(text: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    for raw in text.lines() {
        let line = clean_line(raw);
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            blocks.push(Block {
                title: line.trim().trim_end_matches(':').trim().to_string(),
                lines: Vec::new(),
            });
            continue;
        }
        let Some(block) = blocks.last_mut() else {
            continue;
        };
        match line.find(" : ").or_else(|| {
            // An empty value ends the line right after the colon.
            line.trim_end().strip_suffix(" :").map(|rest| rest.len())
        }) {
            Some(position) => {
                let label = line[..position]
                    .trim()
                    .trim_end_matches(['.', ' '])
                    .to_string();
                let value = line.get(position + 3..).unwrap_or("").trim().to_string();
                block.lines.push((
                    label,
                    if value.is_empty() {
                        Vec::new()
                    } else {
                        vec![value]
                    },
                ));
            }
            None => {
                if let Some((_, values)) = block.lines.last_mut() {
                    values.push(line.trim().to_string());
                }
            }
        }
    }
    blocks
}

/// An IPv4 address as `ipconfig` prints it, without notes such as
/// `(Preferred)`.
pub fn ipv4_in(value: &str) -> Option<std::net::Ipv4Addr> {
    value
        .split(['(', ' ', '%'])
        .next()
        .and_then(|v| v.parse().ok())
}

impl Block {
    /// The IPv4 addresses of this adapter, without subnet masks.
    pub fn ipv4(&self) -> Vec<std::net::Ipv4Addr> {
        self.lines
            .iter()
            .flat_map(|(_, values)| values.iter())
            .filter_map(|v| ipv4_in(v))
            .filter(|a| !is_mask(*a))
            .collect()
    }

    /// The gateway: the IPv4 address on the line whose label names it.
    pub fn gateway(&self) -> Option<std::net::Ipv4Addr> {
        self.lines
            .iter()
            .filter(|(label, _)| label.to_lowercase().contains("gateway"))
            .flat_map(|(_, values)| values.iter())
            .find_map(|v| ipv4_in(v))
    }

    /// The physical address, recognised by its form `00-1A-2B-3C-4D-5E`.
    pub fn mac(&self) -> Option<&str> {
        self.lines
            .iter()
            .flat_map(|(_, values)| values.iter())
            .map(String::as_str)
            .find(|v| is_mac(v))
    }
}

fn is_mask(address: std::net::Ipv4Addr) -> bool {
    let bits = u32::from(address);
    bits != 0 && bits.leading_ones() + bits.trailing_zeros() == 32 && bits.leading_ones() >= 8
}

pub fn is_mac(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

fn ipconfig(s: &mut Session, tail: &str) -> Result<Vec<Block>, String> {
    let output = capture(s, "ipconfig", tail)?;
    let blocks = parse_ipconfig(&output.text);
    if blocks.is_empty() {
        return Err("Windows did not report any network adapter.".to_string());
    }
    Ok(blocks)
}

fn show_block(s: &mut Session, block: &Block) {
    s.blank();
    s.say_styled(Style::Accent, &block.title);
    let width = block
        .lines
        .iter()
        .map(|(label, _)| label.chars().count())
        .max()
        .unwrap_or(0)
        .min(34);
    for (label, values) in &block.lines {
        let mut first = true;
        for value in values {
            let name = if first { label.as_str() } else { "" };
            s.say(&format!("  {}  {value}", ui::fit(name, width)));
            first = false;
        }
    }
}

fn my_ip(s: &mut Session, _args: &Args) -> CmdResult {
    let blocks = ipconfig(s, "")?;
    let connected: Vec<&Block> = blocks.iter().filter(|b| !b.ipv4().is_empty()).collect();
    if connected.is_empty() {
        return Err("This PC is not connected to a network.".to_string());
    }
    for block in connected {
        show_block(s, block);
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        "These are addresses on your local network. For the address the internet sees, type: public ip",
    );
    Ok(())
}

fn network_adapters(s: &mut Session, _args: &Args) -> CmdResult {
    let blocks = ipconfig(s, "/all")?;
    for block in &blocks {
        show_block(s, block);
    }
    Ok(())
}

fn mac_address(s: &mut Session, _args: &Args) -> CmdResult {
    let blocks = ipconfig(s, "/all")?;
    let found: Vec<(&Block, &str)> = blocks
        .iter()
        .filter_map(|b| b.mac().map(|m| (b, m)))
        .collect();
    if found.is_empty() {
        return Err("Windows did not report a physical address for any adapter.".to_string());
    }
    s.blank();
    for (block, mac) in found {
        let state = if block.ipv4().is_empty() {
            "not connected"
        } else {
            "connected"
        };
        s.say(&format!(
            "{}  {}  {}",
            mac,
            ui::fit(&block.title, 44),
            s.paint(Style::Dim, state)
        ));
    }
    Ok(())
}

// ---------- public ip ----------

/// Accepts the answer of the address service only when it is an address.
pub fn read_public_ip(text: &str) -> Option<IpAddr> {
    text.trim().parse().ok()
}

fn public_ip(s: &mut Session, _args: &Args) -> CmdResult {
    let attempts = [
        ("curl.exe", format!("-s -m 8 {PUBLIC_IP_SERVICE}")),
        (
            "powershell.exe",
            format!(
                "-NoLogo -NoProfile -Command \"(Invoke-WebRequest -UseBasicParsing -TimeoutSec 8 {PUBLIC_IP_SERVICE}).Content\""
            ),
        ),
    ];
    let mut unsupported = false;
    for (program, tail) in attempts {
        match s.tools.capture(program, &tail) {
            Ok(output) => {
                if let Some(address) = read_public_ip(&output.text) {
                    s.say(&format!(
                        "Public address: {}",
                        s.paint(Style::Accent, &address.to_string())
                    ));
                    s.say_styled(
                        Style::Dim,
                        "Answered by api.ipify.org. This is the address websites see for your connection.",
                    );
                    return Ok(());
                }
            }
            Err(ToolError::Unsupported) => unsupported = true,
            Err(_) => {}
        }
    }
    if unsupported {
        return Err(ToolError::Unsupported.to_string());
    }
    Err(NO_INTERNET_ANSWER.to_string())
}

// ---------- Wi-Fi ----------

/// A Wi-Fi network in range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub name: String,
    /// The strongest signal of its access points, 0 to 100.
    pub signal: Option<u8>,
    pub security: String,
}

/// Why `netsh wlan` could not answer, in the words shown to the user.
pub fn wifi_problem(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    if lower.contains("location") {
        Some(WIFI_NEEDS_LOCATION)
    } else if lower.contains("wlansvc") || lower.contains("autoconfig") {
        Some(WIFI_SERVICE_OFF)
    } else if lower.contains("no wireless interface") {
        Some(NO_WIFI_ADAPTER)
    } else {
        None
    }
}

/// Reads `netsh wlan show networks mode=bssid`. A network starts with
/// `SSID <number> : <name>` at the left edge; its details are indented.
/// The second detail line is the security; signal values end with `%`.
pub fn parse_wifi_networks(text: &str) -> Vec<WifiNetwork> {
    let mut networks: Vec<WifiNetwork> = Vec::new();
    let mut detail = 0usize;
    for raw in text.lines() {
        let line = clean_line(raw);
        let Some((label, value)) = line
            .split_once(" : ")
            .or_else(|| line.trim_end().strip_suffix(" :").map(|label| (label, "")))
        else {
            continue;
        };
        let value = value.trim();
        let mut words = label.split_whitespace();
        let starts_network = !line.starts_with(' ')
            && words.next() == Some("SSID")
            && words.next().is_some_and(|n| n.parse::<u32>().is_ok());
        if starts_network {
            networks.push(WifiNetwork {
                name: value.to_string(),
                signal: None,
                security: String::new(),
            });
            detail = 0;
            continue;
        }
        let Some(network) = networks.last_mut() else {
            continue;
        };
        if !line.starts_with(' ') {
            continue;
        }
        detail += 1;
        if detail == 2 {
            network.security = value.to_string();
        }
        if let Some(number) = value.strip_suffix('%') {
            if let Ok(signal) = number.trim().parse::<u8>() {
                if network.signal.is_none_or(|s| signal > s) {
                    network.signal = Some(signal);
                }
            }
        }
    }
    networks.sort_by(|a, b| b.signal.cmp(&a.signal).then(a.name.cmp(&b.name)));
    networks
}

/// Reads `netsh wlan show profiles`: the names of the saved networks are
/// the values of the indented `label : name` lines.
pub fn parse_wifi_profiles(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = clean_line(raw);
        if !line.starts_with(' ') {
            continue;
        }
        if let Some((_, value)) = line.split_once(" : ") {
            let value = value.trim();
            if !value.is_empty() && !names.iter().any(|n| n == value) {
                names.push(value.to_string());
            }
        }
    }
    names
}

/// The network this PC is connected to, from `netsh wlan show interfaces`.
pub fn parse_connected_wifi(text: &str) -> Option<String> {
    text.lines().map(clean_line).find_map(|line| {
        let (label, value) = line.split_once(" : ")?;
        (label.trim() == "SSID" && !value.trim().is_empty()).then(|| value.trim().to_string())
    })
}

/// What `netsh wlan show profile name=".." key=clear` says about the
/// password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WifiKey {
    Shown(String),
    /// An open network, or one that signs in with an account.
    NoPassword,
    /// A password exists but Windows did not print it.
    Hidden,
}

pub fn parse_wifi_key(text: &str) -> WifiKey {
    let mut present = None;
    for line in text.lines().map(clean_line) {
        let Some((label, value)) = line.split_once(" : ") else {
            continue;
        };
        let (label, value) = (label.trim().to_lowercase(), value.trim());
        if label == "key content" && !value.is_empty() {
            return WifiKey::Shown(value.to_string());
        }
        if label == "security key" {
            present = Some(value.eq_ignore_ascii_case("present"));
        }
    }
    match present {
        Some(false) => WifiKey::NoPassword,
        _ => WifiKey::Hidden,
    }
}

fn netsh(s: &mut Session, tail: &str) -> Result<ToolOutput, String> {
    let output = capture(s, "netsh", tail)?;
    if let Some(problem) = wifi_problem(&output.text) {
        return Err(problem.to_string());
    }
    Ok(output)
}

fn saved_profiles(s: &mut Session) -> Result<Vec<String>, String> {
    let output = netsh(s, "wlan show profiles")?;
    if output.code != 0 && parse_wifi_profiles(&output.text).is_empty() {
        return Err(NO_WIFI_ADAPTER.to_string());
    }
    Ok(parse_wifi_profiles(&output.text))
}

/// Finds a saved network by the name the user typed, ignoring letter case.
pub fn match_profile<'a>(saved: &'a [String], typed: &str) -> Result<&'a str, String> {
    let typed = typed.trim().trim_matches('"');
    if !safe_in_quotes(typed) {
        return Err("That does not look like a Wi-Fi network name.".to_string());
    }
    if let Some(name) = saved.iter().find(|n| n.eq_ignore_ascii_case(typed)) {
        return Ok(name);
    }
    let lower = typed.to_lowercase();
    let close: Vec<&str> = saved
        .iter()
        .filter(|n| n.to_lowercase().contains(&lower))
        .map(String::as_str)
        .collect();
    Err(if close.is_empty() {
        format!("No saved network called \"{typed}\". Type wifi saved to see the list.")
    } else {
        format!(
            "No saved network called \"{typed}\". Saved networks with a similar name: {}.",
            close.join(", ")
        )
    })
}

fn wifi_list(s: &mut Session, _args: &Args) -> CmdResult {
    let output = netsh(s, "wlan show networks mode=bssid")?;
    let networks = parse_wifi_networks(&output.text);
    if networks.is_empty() {
        return Err(if output.code != 0 {
            NO_WIFI_ADAPTER.to_string()
        } else {
            "No Wi-Fi network is in range, or Wi-Fi is switched off. Turn it on in Windows settings and try again.".to_string()
        });
    }
    let connected = s
        .tools
        .capture("netsh", "wlan show interfaces")
        .ok()
        .and_then(|o| parse_connected_wifi(&o.text));
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{}  {}  Security",
            ui::fit("Network", 32),
            ui::fit_right("Signal", 6)
        ),
    );
    for network in &networks {
        let name = if network.name.is_empty() {
            "(hidden network)"
        } else {
            network.name.as_str()
        };
        let signal = network
            .signal
            .map(|v| format!("{v}%"))
            .unwrap_or_else(|| "-".to_string());
        let mark = if connected.as_deref() == Some(network.name.as_str()) {
            s.paint(Style::Good, "  connected")
        } else {
            String::new()
        };
        s.say(&format!(
            "{}  {}  {}{mark}",
            ui::fit(name, 32),
            ui::fit_right(&signal, 6),
            network.security
        ));
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        &ui::plural(
            networks.len() as u64,
            "network in range.",
            "networks in range.",
        ),
    );
    Ok(())
}

fn wifi_saved(s: &mut Session, _args: &Args) -> CmdResult {
    let saved = saved_profiles(s)?;
    if saved.is_empty() {
        s.say("This PC has no saved Wi-Fi networks.");
        return Ok(());
    }
    s.blank();
    for name in &saved {
        s.say(name);
    }
    s.blank();
    s.say_styled(
        Style::Dim,
        &ui::plural(saved.len() as u64, "saved network.", "saved networks."),
    );
    Ok(())
}

fn wifi_password_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let saved = saved_profiles(s)?;
    let typed = match args.get("name") {
        Some(name) => name.to_string(),
        None => {
            let output = netsh(s, "wlan show interfaces")?;
            parse_connected_wifi(&output.text).ok_or_else(|| NOT_ON_WIFI.to_string())?
        }
    };
    let name = match_profile(&saved, &typed)?.to_string();
    let detail = format!("Network: {name}");
    s.picked = Some(name);
    Ok(Some(detail))
}

fn wifi_password(s: &mut Session, _args: &Args) -> CmdResult {
    let Some(name) = s.picked.clone() else {
        return Err("The network could not be found again. Nothing was shown.".to_string());
    };
    let output = netsh(s, &format!("wlan show profile name=\"{name}\" key=clear"))?;
    match parse_wifi_key(&output.text) {
        WifiKey::Shown(password) => {
            s.say(&format!("Network:  {name}"));
            s.say(&format!("Password: {}", s.paint(Style::Accent, &password)));
            Ok(())
        }
        WifiKey::NoPassword => Err(format!(
            "{name} has no saved password (open network or sign-in with a work account)."
        )),
        WifiKey::Hidden => Err(
            "Windows did not show this password. It may show it to an administrator only: open the shell with \"Run as administrator\" and try again."
                .to_string(),
        ),
    }
}

fn wifi_connect(s: &mut Session, args: &Args) -> CmdResult {
    let typed = args.get("name").unwrap_or_default().to_string();
    let saved = saved_profiles(s)?;
    let Ok(name) = match_profile(&saved, &typed).map(str::to_string) else {
        let typed = typed.trim().trim_matches('"');
        return Err(format!(
            "{typed} is not a saved network. Connect to it once from the Windows Wi-Fi menu so the password is saved; after that, wifi connect works."
        ));
    };
    let output = netsh(s, &format!("wlan connect name=\"{name}\""))?;
    if output.code != 0 {
        return Err(format!(
            "Windows could not connect to {name}. Check that the network is in range: wifi list"
        ));
    }
    s.say_styled(
        Style::Good,
        &format!("Connecting to {name}. Type my ip in a few seconds to check the connection."),
    );
    Ok(())
}

fn wifi_disconnect(s: &mut Session, _args: &Args) -> CmdResult {
    let output = netsh(s, "wlan disconnect")?;
    if output.code != 0 {
        return Err(NO_WIFI_ADAPTER.to_string());
    }
    s.say_styled(
        Style::Good,
        "Disconnected from Wi-Fi. The saved network was kept; Windows may connect again by itself.",
    );
    Ok(())
}

fn wifi_forget_preview(s: &mut Session, args: &Args) -> Result<Option<String>, String> {
    let saved = saved_profiles(s)?;
    let name = match_profile(&saved, args.get("name").unwrap_or_default())?.to_string();
    let detail = format!("Saved network: {name}");
    s.picked = Some(name);
    Ok(Some(detail))
}

fn wifi_forget(s: &mut Session, _args: &Args) -> CmdResult {
    let Some(name) = s.picked.clone() else {
        return Err("The network could not be found again. Nothing was changed.".to_string());
    };
    let output = netsh(s, &format!("wlan delete profile name=\"{name}\""))?;
    let still_saved = saved_profiles(s)
        .map(|saved| saved.iter().any(|n| n == &name))
        .unwrap_or(false);
    if output.code != 0 || still_saved {
        return Err(format!(
            "Windows did not remove {name}. A network saved for all users may need an administrator: open the shell with \"Run as administrator\" and try again."
        ));
    }
    s.say_styled(
        Style::Good,
        &format!("{name} was removed from the saved networks."),
    );
    Ok(())
}

// ---------- ping, trace route, DNS ----------

/// Cleans a typed website name or address: `https://google.com/page`
/// becomes `google.com`. Anything that could not be a name is refused.
pub fn clean_host(typed: &str) -> Result<String, String> {
    const REFUSAL: &str = "That does not look like a website name or address.";
    let mut host = typed.trim().trim_matches('"').trim();
    for scheme in ["https://", "http://"] {
        if host.len() >= scheme.len() && host[..scheme.len()].eq_ignore_ascii_case(scheme) {
            host = &host[scheme.len()..];
        }
    }
    let host = host.split(['/', '?', '#']).next().unwrap_or("");
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '%');
    if host.is_empty()
        || host.len() > 253
        || host.starts_with('-')
        || !host
            .chars()
            .all(|c| allowed(c) || (!c.is_ascii() && c.is_alphanumeric()))
    {
        return Err(REFUSAL.to_string());
    }
    Ok(host.to_string())
}

/// Splits `google.com 10 times` into the address and the count.
pub fn ping_target(typed: &str) -> Result<(String, usize), String> {
    let mut words: Vec<&str> = typed.split_whitespace().collect();
    if words.len() >= 2
        && matches!(
            words[words.len() - 1].to_lowercase().as_str(),
            "times" | "time"
        )
    {
        words.pop();
    }
    let mut count = None;
    if words.len() >= 2 && words[words.len() - 1].chars().all(|c| c.is_ascii_digit()) {
        count = words.pop();
    }
    let count = parse_count(count, 4, 100)?;
    Ok((clean_host(&words.join(" "))?, count))
}

/// True when a ping was answered. The word TTL is in every answer line
/// and is not translated.
pub fn ping_answered(output: &ToolOutput) -> bool {
    output.code == 0 && output.text.to_uppercase().contains("TTL=")
}

fn ping(s: &mut Session, args: &Args) -> CmdResult {
    let (host, count) = ping_target(args.get("host").unwrap_or_default())?;
    let folder = s.folder.clone();
    let code = s
        .tools
        .stream("ping", &format!("-n {count} {host}"), &folder)
        .map_err(tool_text)?;
    s.last_exit_code = code;
    if code != 0 {
        s.say_styled(
            Style::Dim,
            &format!(
                "{host} did not answer. It may be off, or it may block ping; many websites do."
            ),
        );
    }
    Ok(())
}

fn trace_route(s: &mut Session, args: &Args) -> CmdResult {
    let host = clean_host(args.get("host").unwrap_or_default())?;
    s.say_styled(
        Style::Dim,
        "Tracing can take a minute. Press Ctrl+C to stop it.",
    );
    let folder = s.folder.clone();
    s.last_exit_code = s
        .tools
        .stream("tracert", &host, &folder)
        .map_err(tool_text)?;
    Ok(())
}

/// Asks the system for the addresses of a name.
pub fn resolve(host: &str) -> Result<Vec<IpAddr>, String> {
    let mut addresses: Vec<IpAddr> = (host, 0)
        .to_socket_addrs()
        .map_err(|_| {
            format!(
                "No address was found for \"{host}\". Check the spelling, or type internet check."
            )
        })?
        .map(|a| a.ip())
        .collect();
    addresses.sort();
    addresses.dedup();
    Ok(addresses)
}

fn dns_lookup(s: &mut Session, args: &Args) -> CmdResult {
    let host = clean_host(args.get("host").unwrap_or_default())?;
    let addresses = resolve(&host)?;
    s.say(&format!(
        "{host} has {}:",
        ui::plural(addresses.len() as u64, "address", "addresses")
    ));
    for address in addresses {
        let kind = if address.is_ipv4() { "IPv4" } else { "IPv6" };
        s.say(&format!("  {kind}  {address}"));
    }
    Ok(())
}

fn flush_dns_preview(_s: &mut Session, _args: &Args) -> Result<Option<String>, String> {
    Ok(Some(
        "Windows command: ipconfig /flushdns. Saved networks and settings are not touched."
            .to_string(),
    ))
}

fn flush_dns(s: &mut Session, _args: &Args) -> CmdResult {
    let output = capture(s, "ipconfig", "/flushdns")?;
    if output.code != 0 {
        return Err("Windows did not clear the DNS cache. Nothing was changed.".to_string());
    }
    s.say_styled(Style::Good, "The DNS cache was cleared.");
    Ok(())
}

// ---------- internet check ----------

/// One step of `internet check`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub title: String,
    pub passed: bool,
    /// Shown when the step failed: what it means.
    pub meaning: &'static str,
}

fn step(s: &mut Session, number: usize, step: &Step) {
    let mark = if step.passed {
        s.paint(Style::Good, "OK    ")
    } else {
        s.paint(Style::Danger, "FAILED")
    };
    s.say(&format!("{number}. {mark}  {}", step.title));
    if !step.passed {
        s.say(&format!("          {}", step.meaning));
    }
}

fn internet_check(s: &mut Session, _args: &Args) -> CmdResult {
    let blocks = ipconfig(s, "")?;
    let address = blocks.iter().flat_map(|b| b.ipv4()).next();
    let gateway = blocks.iter().find_map(Block::gateway);
    s.blank();
    let first = Step {
        title: match address {
            Some(a) => format!("This PC has a network address ({a})."),
            None => "This PC has no network address.".to_string(),
        },
        passed: address.is_some(),
        meaning: "The PC is not connected. Check the cable, or connect to Wi-Fi.",
    };
    step(s, 1, &first);
    if !first.passed {
        return Ok(());
    }
    let answered = |s: &mut Session, target: &str| -> Result<bool, String> {
        Ok(ping_answered(&capture(
            s,
            "ping",
            &format!("-n 1 -w 2000 {target}"),
        )?))
    };
    let second = match gateway {
        Some(g) => Step {
            title: format!("The router ({g}) answers."),
            passed: answered(s, &g.to_string())?,
            meaning: "The router does not answer. Restart the router, or check the Wi-Fi signal.",
        },
        None => Step {
            title: "Windows reports no router (gateway) for this connection.".to_string(),
            passed: false,
            meaning: "Without a router the PC cannot reach the internet. Reconnect to the network.",
        },
    };
    // Some routers do not answer test messages, so the check goes on.
    let router_title = second.title.clone();
    let router_passed = second.passed;
    if router_passed {
        step(s, 2, &second);
    }
    let third = Step {
        title: format!("The internet ({PUBLIC_TEST_ADDRESS}) answers."),
        passed: answered(s, PUBLIC_TEST_ADDRESS)?,
        meaning: if router_passed {
            "The router answers but the internet does not: the problem is with your provider or router, not this PC."
        } else {
            "Neither the router nor the internet answers. Restart the router, or check the Wi-Fi signal."
        },
    };
    if !router_passed {
        if third.passed {
            s.say(&format!(
                "2. {}  {router_title} It does not answer test messages, which is normal for some routers.",
                s.paint(Style::Dim, "SKIP  ")
            ));
        } else {
            step(s, 2, &second);
        }
    }
    step(s, 3, &third);
    if !third.passed {
        return Ok(());
    }
    let fourth = Step {
        title: format!("Website names are found ({PUBLIC_TEST_NAME})."),
        passed: resolve(PUBLIC_TEST_NAME).is_ok_and(|a| !a.is_empty()),
        meaning: "The internet answers but names are not found: the DNS server is the problem. Try flush dns, or restart the router.",
    };
    step(s, 4, &fourth);
    if fourth.passed {
        s.blank();
        s.say_styled(Style::Good, "The internet connection is working.");
    }
    Ok(())
}

// ---------- ports ----------

fn name_of(all: &[ProcessInfo], pid: u32) -> String {
    all.iter()
        .find(|p| p.pid == pid)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "System process (name hidden without administrator rights)".to_string())
}

/// The listening ports in order, one line per port and process.
pub fn port_rows(listeners: &[(u16, u32)], all: &[ProcessInfo]) -> Vec<(u16, u32, String)> {
    let mut rows: Vec<(u16, u32, String)> = listeners
        .iter()
        .map(|(port, pid)| (*port, *pid, name_of(all, *pid)))
        .collect();
    rows.sort();
    rows.dedup();
    rows
}

fn show_ports(s: &mut Session, rows: &[(u16, u32, String)]) {
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{}  {}  Program",
            ui::fit_right("Port", 6),
            ui::fit_right("PID", 7)
        ),
    );
    for (port, pid, name) in rows {
        s.say(&format!(
            "{}  {}  {name}",
            ui::fit_right(&port.to_string(), 6),
            ui::fit_right(&pid.to_string(), 7)
        ));
    }
}

fn listening(_s: &mut Session) -> Result<Vec<(u16, u32, String)>, String> {
    let listeners = platform::tcp_listeners().map_err(|e| e.to_string())?;
    let all = platform::processes().map_err(|e| e.to_string())?;
    Ok(port_rows(&listeners, &all))
}

fn open_ports(s: &mut Session, _args: &Args) -> CmdResult {
    let rows = listening(s)?;
    if rows.is_empty() {
        s.say("No program is listening on a TCP port.");
        return Ok(());
    }
    show_ports(s, &rows);
    s.blank();
    s.say_styled(
        Style::Dim,
        &format!(
            "{} To free one, type: kill port <number>",
            ui::plural(
                rows.len() as u64,
                "listening TCP port.",
                "listening TCP ports."
            )
        ),
    );
    Ok(())
}

fn who_uses_port(s: &mut Session, args: &Args) -> CmdResult {
    let port = parse_port(args.get("port").unwrap_or_default()).map_err(|_| {
        "A port is a number from 1 to 65535, for example: who uses port 3000".to_string()
    })?;
    let rows: Vec<(u16, u32, String)> = listening(s)?
        .into_iter()
        .filter(|(p, _, _)| *p == port)
        .collect();
    if rows.is_empty() {
        s.say(&format!("No program is listening on TCP port {port}."));
        return Ok(());
    }
    show_ports(s, &rows);
    Ok(())
}

// ---------- network reset ----------

/// The Windows command behind `network reset`.
pub const NETWORK_RESET_COMMAND: &str = "netcfg -d";

fn remote_note() -> Option<&'static str> {
    std::env::var("SESSIONNAME")
        .is_ok_and(|n| n.to_uppercase().starts_with("RDP"))
        .then_some("You are connected remotely. This will cut your connection to this PC.")
}

fn network_reset_preview(s: &mut Session, _args: &Args) -> Result<Option<String>, String> {
    let saved = s
        .tools
        .capture("netsh", "wlan show profiles")
        .ok()
        .filter(|o| o.code == 0)
        .map(|o| parse_wifi_profiles(&o.text).len())
        .filter(|count| *count > 0);
    // The number of saved networks is named only when Windows reported it.
    let saved = saved.map_or(String::new(), |count| {
        format!(
            " {} on this PC.",
            ui::plural(count as u64, "saved Wi-Fi network", "saved Wi-Fi networks")
        )
    });
    let mut detail = format!(
        "Windows command: {NETWORK_RESET_COMMAND}, run in an administrator window.{saved} VPN and virtual network software may need to be set up again."
    );
    if let Some(note) = remote_note() {
        detail.push(' ');
        detail.push_str(note);
    }
    Ok(Some(detail))
}

fn network_reset(s: &mut Session, _args: &Args) -> CmdResult {
    let folder = s.folder.clone();
    s.tools
        .elevated(NETWORK_RESET_COMMAND, &folder)
        .map_err(tool_text)?;
    s.say_styled(
        Style::Good,
        "The reset is running in a separate administrator window. When it has finished, restart the PC to complete it.",
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const IPCONFIG_ALL: &str = "\r\nWindows IP Configuration\r\n\r\n   Host Name . . . . . . . . . . . . : ALI-PC\r\n   Primary Dns Suffix  . . . . . . . : \r\n\r\nEthernet adapter Ethernet:\r\n\r\n   Media State . . . . . . . . . . . : Media disconnected\r\n   Connection-specific DNS Suffix  . : \r\n   Description . . . . . . . . . . . : Realtek PCIe GbE Family Controller\r\n   Physical Address. . . . . . . . . : 00-E0-4C-68-01-AB\r\n\r\nWireless LAN adapter Wi-Fi:\r\n\r\n   Connection-specific DNS Suffix  . : home\r\n   Description . . . . . . . . . . . : Intel(R) Wi-Fi 6 AX201 160MHz\r\n   Physical Address. . . . . . . . . : 3C-58-C2-11-22-33\r\n   DHCP Enabled. . . . . . . . . . . : Yes\r\n   Link-local IPv6 Address . . . . . : fe80::1c2d:3e4f:5a6b:7c8d%12(Preferred) \r\n   IPv4 Address. . . . . . . . . . . : 192.168.1.23(Preferred) \r\n   Subnet Mask . . . . . . . . . . . : 255.255.255.0\r\n   Default Gateway . . . . . . . . . : fe80::1%12\r\n                                       192.168.1.1\r\n   DNS Servers . . . . . . . . . . . : 192.168.1.1\r\n                                       8.8.8.8\r\n";

    #[test]
    fn ipconfig_is_read_into_adapters() {
        let blocks = parse_ipconfig(IPCONFIG_ALL);
        let titles: Vec<&str> = blocks.iter().map(|b| b.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Windows IP Configuration",
                "Ethernet adapter Ethernet",
                "Wireless LAN adapter Wi-Fi"
            ]
        );
        assert_eq!(
            blocks[0].lines[0],
            ("Host Name".to_string(), vec!["ALI-PC".to_string()])
        );
        assert_eq!(
            blocks[0].lines[1],
            ("Primary Dns Suffix".to_string(), vec![])
        );
        // The cable adapter is not connected: no address, but a MAC.
        assert!(blocks[1].ipv4().is_empty());
        assert_eq!(blocks[1].mac(), Some("00-E0-4C-68-01-AB"));
        assert_eq!(blocks[1].gateway(), None);
        // The Wi-Fi adapter: the mask is not an address of the PC, and the
        // gateway is the IPv4 one on the second line.
        let wifi = &blocks[2];
        assert_eq!(wifi.ipv4()[0].to_string(), "192.168.1.23");
        assert_eq!(wifi.gateway().unwrap().to_string(), "192.168.1.1");
        assert_eq!(wifi.mac(), Some("3C-58-C2-11-22-33"));
        let dns = wifi.lines.iter().find(|(l, _)| l == "DNS Servers").unwrap();
        assert_eq!(dns.1, ["192.168.1.1", "8.8.8.8"]);
        assert!(parse_ipconfig("").is_empty());
    }

    #[test]
    fn masks_and_macs_are_recognised_by_their_form() {
        assert!(is_mask("255.255.255.0".parse().unwrap()));
        assert!(is_mask("255.255.252.0".parse().unwrap()));
        assert!(!is_mask("192.168.1.1".parse().unwrap()));
        assert!(!is_mask("10.0.0.0".parse().unwrap()));
        assert!(is_mac("00-1A-2b-3C-4D-5E"));
        assert!(!is_mac("00-1A-2B-3C-4D"));
        assert!(!is_mac("192.168.1.1"));
        assert_eq!(
            ipv4_in("10.0.0.5(Preferred)").unwrap().to_string(),
            "10.0.0.5"
        );
        assert_eq!(ipv4_in("fe80::1%12"), None);
    }

    const NETWORKS: &str = "\r\nInterface name : Wi-Fi \r\nThere are 3 networks currently visible. \r\n\r\nSSID 1 : Home Network\r\n    Network type            : Infrastructure\r\n    Authentication          : WPA2-Personal\r\n    Encryption              : CCMP \r\n    BSSID 1                 : aa:bb:cc:dd:ee:01\r\n         Signal             : 62%  \r\n         Radio type         : 802.11ac\r\n         Channel            : 36 \r\n    BSSID 2                 : aa:bb:cc:dd:ee:02\r\n         Signal             : 88%  \r\n\r\nSSID 2 : \r\n    Network type            : Infrastructure\r\n    Authentication          : WPA3-Personal\r\n    Encryption              : CCMP \r\n    BSSID 1                 : aa:bb:cc:dd:ee:03\r\n         Signal             : 40%  \r\n\r\nSSID 3 : Cafe 2G\r\n    Network type            : Infrastructure\r\n    Authentication          : Open\r\n    Encryption              : None \r\n    BSSID 1                 : aa:bb:cc:dd:ee:04\r\n         Signal             : 95%  \r\n";

    #[test]
    fn wifi_networks_are_read_and_sorted_by_signal() {
        let networks = parse_wifi_networks(NETWORKS);
        assert_eq!(networks.len(), 3);
        assert_eq!(
            networks[0],
            WifiNetwork {
                name: "Cafe 2G".to_string(),
                signal: Some(95),
                security: "Open".to_string()
            }
        );
        // The strongest access point of a network counts.
        assert_eq!(networks[1].name, "Home Network");
        assert_eq!(networks[1].signal, Some(88));
        assert_eq!(networks[1].security, "WPA2-Personal");
        // A hidden network has an empty name.
        assert_eq!(networks[2].name, "");
        assert_eq!(networks[2].signal, Some(40));
        assert!(parse_wifi_networks("There is no wireless interface on the system.").is_empty());
    }

    #[test]
    fn wifi_problems_get_their_own_plain_message() {
        assert_eq!(
            wifi_problem("There is no wireless interface on the system."),
            Some(NO_WIFI_ADAPTER)
        );
        assert_eq!(
            wifi_problem("The Wireless AutoConfig Service (wlansvc) is not running."),
            Some(WIFI_SERVICE_OFF)
        );
        assert_eq!(
            wifi_problem(
                "Network shell commands need location permission to access WLAN information."
            ),
            Some(WIFI_NEEDS_LOCATION)
        );
        assert_eq!(wifi_problem(NETWORKS), None);
    }

    #[test]
    fn saved_networks_and_the_connected_one_are_read() {
        let text = "\r\nProfiles on interface Wi-Fi:\r\n\r\nGroup policy profiles (read only)\r\n---------------------------------\r\n    <None>\r\n\r\nUser profiles\r\n-------------\r\n    All User Profile     : Home Network\r\n    All User Profile     : Cafe 2G\r\n    Current User Profile : Office\r\n";
        let saved = parse_wifi_profiles(text);
        assert_eq!(saved, ["Home Network", "Cafe 2G", "Office"]);
        assert_eq!(match_profile(&saved, "home network"), Ok("Home Network"));
        assert_eq!(match_profile(&saved, "\"Cafe 2G\""), Ok("Cafe 2G"));
        let error = match_profile(&saved, "cafe").unwrap_err();
        assert!(error.contains("similar name: Cafe 2G"), "{error}");
        let error = match_profile(&saved, "Hotel").unwrap_err();
        assert!(error.contains("wifi saved"), "{error}");
        assert!(match_profile(&saved, "a\" & calc \"").is_err());

        let interfaces = "\r\nThere is 1 interface on the system: \r\n\r\n    Name                   : Wi-Fi\r\n    State                  : connected\r\n    SSID                   : Home Network\r\n    BSSID                  : aa:bb:cc:dd:ee:02\r\n    Profile                : Home Network \r\n";
        assert_eq!(
            parse_connected_wifi(interfaces).as_deref(),
            Some("Home Network")
        );
        assert_eq!(
            parse_connected_wifi("    Name   : Wi-Fi\r\n    State  : disconnected\r\n"),
            None
        );
    }

    #[test]
    fn the_wifi_password_is_read_or_its_absence_explained() {
        let shown = "Security settings \r\n----------------- \r\n    Authentication         : WPA2-Personal\r\n    Cipher                 : CCMP\r\n    Security key           : Present\r\n    Key Content            : correct horse 42\r\n";
        assert_eq!(
            parse_wifi_key(shown),
            WifiKey::Shown("correct horse 42".to_string())
        );
        let open = "    Authentication         : Open\r\n    Cipher                 : None\r\n    Security key           : Absent\r\n";
        assert_eq!(parse_wifi_key(open), WifiKey::NoPassword);
        let hidden = "    Authentication         : WPA2-Personal\r\n    Security key           : Present\r\n";
        assert_eq!(parse_wifi_key(hidden), WifiKey::Hidden);
        assert_eq!(parse_wifi_key(""), WifiKey::Hidden);
    }

    #[test]
    fn typed_addresses_are_cleaned_or_refused() {
        assert_eq!(
            clean_host("https://google.com/"),
            Ok("google.com".to_string())
        );
        assert_eq!(
            clean_host("HTTP://Example.org/a/b?c=1"),
            Ok("Example.org".to_string())
        );
        assert_eq!(clean_host(" 192.168.1.1 "), Ok("192.168.1.1".to_string()));
        assert_eq!(clean_host("fe80::1%12"), Ok("fe80::1%12".to_string()));
        for bad in [
            "a b", "x&calc", "x|y", "a;b", "-t", "", "a\"b", "a>b", "a^b", "<x>",
        ] {
            assert!(clean_host(bad).is_err(), "{bad}");
        }
        assert_eq!(ping_target("google.com"), Ok(("google.com".to_string(), 4)));
        assert_eq!(
            ping_target("google.com 10 times"),
            Ok(("google.com".to_string(), 10))
        );
        assert_eq!(
            ping_target("google.com 2"),
            Ok(("google.com".to_string(), 2))
        );
        assert_eq!(
            ping_target("https://github.com/ 1 time"),
            Ok(("github.com".to_string(), 1))
        );
        assert!(ping_target("google.com 0 times").is_err());
        assert!(ping_target("google.com 500").is_err());
        assert!(ping_target("a b").is_err());
    }

    #[test]
    fn a_ping_counts_as_answered_only_with_a_reply_line() {
        let ok = ToolOutput {
            code: 0,
            text: "Reply from 1.1.1.1: bytes=32 time=12ms TTL=57".to_string(),
        };
        assert!(ping_answered(&ok));
        // "Destination host unreachable" also ends with code 0 on Windows.
        let unreachable = ToolOutput {
            code: 0,
            text: "Reply from 192.168.1.23: Destination host unreachable.".to_string(),
        };
        assert!(!ping_answered(&unreachable));
        let lost = ToolOutput {
            code: 1,
            text: "Request timed out.".to_string(),
        };
        assert!(!ping_answered(&lost));
    }

    #[test]
    fn the_public_address_must_be_an_address() {
        assert_eq!(
            read_public_ip("203.0.113.7\n").unwrap().to_string(),
            "203.0.113.7"
        );
        assert!(read_public_ip("2001:db8::1").is_some());
        assert!(read_public_ip("<html>Sign in to the network</html>").is_none());
        assert!(read_public_ip("").is_none());
    }

    #[test]
    fn names_are_looked_up_and_ports_are_listed_in_order() {
        let addresses = resolve("localhost").unwrap();
        assert!(addresses.iter().any(|a| a.is_loopback()));

        let all = vec![ProcessInfo {
            pid: 4000,
            name: "node.exe".to_string(),
            memory: 0,
            cpu_time: 0,
        }];
        let rows = port_rows(&[(3000, 4000), (80, 4), (3000, 4000)], &all);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, 80);
        assert!(rows[0].2.starts_with("System process"));
        assert_eq!(rows[1], (3000, 4000, "node.exe".to_string()));
    }
}
