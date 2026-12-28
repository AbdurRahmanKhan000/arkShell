//! A small terminal screen: the grid of characters the custom window
//! draws, and the escape-sequence reader that fills it.
//!
//! Both the shell's own output and the output of programs running under
//! ConPTY arrive as text with ANSI/VT escape sequences. This module turns
//! that stream into styled cells the window can paint, keep in scroll-back,
//! select, copy and search. It is plain code with no Windows calls, so it
//! is tested on every system.

use std::collections::VecDeque;

/// How many lines of scroll-back are kept.
pub const SCROLLBACK_LIMIT: usize = 5000;

/// A colour of one character cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Colour {
    #[default]
    Default,
    /// One of the 256 palette colours.
    Indexed(u8),
    Rgb(u8, u8, u8),
}

/// One character cell of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Colour,
    pub bg: Colour,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    /// Second half of a wide character; drawn as part of the first half.
    pub wide_tail: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            ch: ' ',
            fg: Colour::Default,
            bg: Colour::Default,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
            wide_tail: false,
        }
    }
}

/// The current writing style, changed by SGR sequences.
#[derive(Debug, Clone, Copy, Default)]
struct Attrs {
    fg: Colour,
    bg: Colour,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    inverse: bool,
}

/// Visible width of a character in cells: 0, 1 or 2. A small table for
/// combining marks and the wide East Asian / emoji ranges; everything
/// else is one cell, which covers the text Windows tools print.
pub fn char_width(c: char) -> usize {
    let n = c as u32;
    if n == 0 {
        return 0;
    }
    if (0x300..=0x36f).contains(&n)
        || (0x1ab0..=0x1aff).contains(&n)
        || (0x1dc0..=0x1dff).contains(&n)
        || (0x20d0..=0x20ff).contains(&n)
        || (0xfe20..=0xfe2f).contains(&n)
        || n == 0x200d
        || n == 0xfe0f
    {
        return 0;
    }
    if (0x1100..=0x115f).contains(&n)
        || (0x2e80..=0xa4cf).contains(&n)
        || (0xac00..=0xd7a3).contains(&n)
        || (0xf900..=0xfaff).contains(&n)
        || (0xfe30..=0xfe4f).contains(&n)
        || (0xff00..=0xff60).contains(&n)
        || (0xffe0..=0xffe6).contains(&n)
        || (0x1f300..=0x1f64f).contains(&n)
        || (0x1f900..=0x1f9ff).contains(&n)
        || (0x20000..=0x3fffd).contains(&n)
    {
        return 2;
    }
    1
}

/// The terminal screen plus its scroll-back.
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    /// Lines that scrolled off the top, oldest first.
    pub scrollback: VecDeque<Vec<Cell>>,
    /// The visible screen, `rows` lines of `cols` cells.
    pub screen: Vec<Vec<Cell>>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cursor_visible: bool,
    attrs: Attrs,
    saved: Option<(usize, usize, Attrs)>,
    scroll_top: usize,
    scroll_bottom: usize,
    wrap_pending: bool,
    insert_mode: bool,
    /// Saved main screen while a full-screen program uses the alternate.
    alt_saved: Option<(Vec<Vec<Cell>>, usize, usize)>,
    /// Bytes of an escape sequence or UTF-8 character not yet complete.
    pending: Vec<u8>,
    /// Title a program asked for (OSC 0/2), when it set one.
    pub title: Option<String>,
}

impl Grid {
    pub fn new(cols: usize, rows: usize) -> Grid {
        let cols = cols.max(10);
        let rows = rows.max(3);
        Grid {
            cols,
            rows,
            scrollback: VecDeque::new(),
            screen: vec![vec![Cell::default(); cols]; rows],
            cursor_x: 0,
            cursor_y: 0,
            cursor_visible: true,
            attrs: Attrs::default(),
            saved: None,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            wrap_pending: false,
            insert_mode: false,
            alt_saved: None,
            pending: Vec::new(),
            title: None,
        }
    }

    /// Every line the window can show: scroll-back first, then the
    /// screen with its empty tail rows trimmed (the cursor row stays).
    pub fn total_lines(&self) -> usize {
        self.scrollback.len() + self.screen_used_rows()
    }

    fn screen_used_rows(&self) -> usize {
        let mut used = self.cursor_y + 1;
        for (y, row) in self.screen.iter().enumerate() {
            if row.iter().any(|c| c.ch != ' ' || c.bg != Colour::Default) {
                used = used.max(y + 1);
            }
        }
        used.min(self.rows)
    }

    /// One line by its number in the whole history, when it exists.
    pub fn line(&self, index: usize) -> Option<&[Cell]> {
        if index < self.scrollback.len() {
            self.scrollback.get(index).map(|l| l.as_slice())
        } else {
            self.screen
                .get(index - self.scrollback.len())
                .map(|l| l.as_slice())
        }
    }

    /// The plain text of one history line, trimmed at the right.
    pub fn line_text(&self, index: usize) -> String {
        match self.line(index) {
            Some(cells) => cells
                .iter()
                .filter(|c| !c.wide_tail)
                .map(|c| c.ch)
                .collect::<String>()
                .trim_end()
                .to_string(),
            None => String::new(),
        }
    }

    /// All history as plain text, for copy-all and searching.
    pub fn all_text(&self) -> String {
        (0..self.total_lines())
            .map(|i| self.line_text(i))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Finds every line containing `needle` (letter case ignored).
    /// Returns history line numbers.
    pub fn find_lines(&self, needle: &str) -> Vec<usize> {
        if needle.is_empty() {
            return Vec::new();
        }
        let wanted = needle.to_lowercase();
        (0..self.total_lines())
            .filter(|&i| self.line_text(i).to_lowercase().contains(&wanted))
            .collect()
    }

    /// Changes the size, keeping as much text as fits. Lines are cut or
    /// padded to the new width; extra screen rows move to scroll-back.
    pub fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(10);
        let rows = rows.max(3);
        if cols == self.cols && rows == self.rows {
            return;
        }
        for line in self.scrollback.iter_mut() {
            line.resize(cols, Cell::default());
        }
        for row in self.screen.iter_mut() {
            row.resize(cols, Cell::default());
        }
        if rows < self.rows {
            // Keep the cursor visible: move top rows to scroll-back.
            let excess = self.rows - rows;
            let move_up = excess.min(self.cursor_y);
            for _ in 0..move_up {
                let line = self.screen.remove(0);
                self.push_scrollback(line);
                self.screen.push(vec![Cell::default(); cols]);
                self.cursor_y -= 1;
            }
            self.screen.truncate(rows);
        } else {
            while self.screen.len() < rows {
                self.screen.push(vec![Cell::default(); cols]);
            }
        }
        self.cols = cols;
        self.rows = rows;
        self.cursor_x = self.cursor_x.min(cols - 1);
        self.cursor_y = self.cursor_y.min(rows - 1);
        self.scroll_top = 0;
        self.scroll_bottom = rows - 1;
        self.wrap_pending = false;
        if let Some((saved, _, _)) = &mut self.alt_saved {
            for row in saved.iter_mut() {
                row.resize(cols, Cell::default());
            }
            saved.resize(rows, vec![Cell::default(); cols]);
        }
    }

    fn push_scrollback(&mut self, line: Vec<Cell>) {
        if self.alt_saved.is_some() {
            return;
        }
        self.scrollback.push_back(line);
        while self.scrollback.len() > SCROLLBACK_LIMIT {
            self.scrollback.pop_front();
        }
    }

    /// Clears screen and scroll-back (`clear` keeps the banner by
    /// printing it again afterwards, as in the console).
    pub fn clear_all(&mut self) {
        self.scrollback.clear();
        self.screen = vec![vec![Cell::default(); self.cols]; self.rows];
        self.cursor_x = 0;
        self.cursor_y = 0;
        self.wrap_pending = false;
    }

    /// Feeds text (the shell's own output) into the screen.
    pub fn feed(&mut self, text: &str) {
        self.feed_bytes(text.as_bytes());
    }

    /// Feeds raw bytes (ConPTY output). Incomplete UTF-8 or escape
    /// sequences at the end are kept for the next call.
    pub fn feed_bytes(&mut self, bytes: &[u8]) {
        let mut data = std::mem::take(&mut self.pending);
        data.extend_from_slice(bytes);
        let mut i = 0;
        while i < data.len() {
            let b = data[i];
            match b {
                0x1b => match self.escape(&data[i..]) {
                    Some(used) => i += used,
                    None => break, // incomplete; wait for more bytes
                },
                b'\r' => {
                    self.cursor_x = 0;
                    self.wrap_pending = false;
                    i += 1;
                }
                b'\n' | 0x0b | 0x0c => {
                    self.line_feed();
                    i += 1;
                }
                0x08 => {
                    self.cursor_x = self.cursor_x.saturating_sub(1);
                    self.wrap_pending = false;
                    i += 1;
                }
                b'\t' => {
                    let next = ((self.cursor_x / 8) + 1) * 8;
                    self.cursor_x = next.min(self.cols - 1);
                    self.wrap_pending = false;
                    i += 1;
                }
                0x07 => i += 1, // bell: nothing to draw
                0x00..=0x1f | 0x7f => i += 1,
                _ => {
                    // One UTF-8 character.
                    let rest = &data[i..];
                    match std::str::from_utf8(rest) {
                        Ok(text) => {
                            let c = text.chars().next().unwrap_or(' ');
                            self.put_char(c);
                            i += c.len_utf8();
                        }
                        Err(e) if e.valid_up_to() > 0 => {
                            let text = std::str::from_utf8(&rest[..e.valid_up_to()]).unwrap();
                            let c = text.chars().next().unwrap_or(' ');
                            self.put_char(c);
                            i += c.len_utf8();
                        }
                        Err(e) if e.error_len().is_none() && rest.len() < 4 => break,
                        Err(_) => {
                            self.put_char('\u{fffd}');
                            i += 1;
                        }
                    }
                }
            }
        }
        self.pending = data[i..].to_vec();
    }

    fn line_feed(&mut self) {
        self.wrap_pending = false;
        if self.cursor_y == self.scroll_bottom {
            self.scroll_up(1);
        } else if self.cursor_y + 1 < self.rows {
            self.cursor_y += 1;
        }
    }

    fn scroll_up(&mut self, count: usize) {
        for _ in 0..count {
            let line = self.screen.remove(self.scroll_top);
            if self.scroll_top == 0 {
                self.push_scrollback(line);
            }
            self.screen
                .insert(self.scroll_bottom, vec![Cell::default(); self.cols]);
        }
    }

    fn scroll_down(&mut self, count: usize) {
        for _ in 0..count {
            self.screen.remove(self.scroll_bottom);
            self.screen
                .insert(self.scroll_top, vec![Cell::default(); self.cols]);
        }
    }

    fn put_char(&mut self, c: char) {
        let width = char_width(c);
        if width == 0 {
            return;
        }
        if self.wrap_pending {
            self.cursor_x = 0;
            self.line_feed();
        }
        if self.cursor_x + width > self.cols {
            self.cursor_x = 0;
            self.line_feed();
        }
        if self.insert_mode {
            let row = &mut self.screen[self.cursor_y];
            for _ in 0..width {
                row.insert(self.cursor_x, Cell::default());
                row.truncate(self.cols);
            }
        }
        let (fg, bg) = if self.attrs.inverse {
            (self.attrs.bg, self.attrs.fg)
        } else {
            (self.attrs.fg, self.attrs.bg)
        };
        let cell = Cell {
            ch: c,
            fg,
            bg,
            bold: self.attrs.bold,
            dim: self.attrs.dim,
            italic: self.attrs.italic,
            underline: self.attrs.underline,
            wide_tail: false,
        };
        let x = self.cursor_x;
        let y = self.cursor_y;
        self.screen[y][x] = cell;
        if width == 2 && x + 1 < self.cols {
            self.screen[y][x + 1] = Cell {
                ch: ' ',
                wide_tail: true,
                ..cell
            };
        }
        if x + width >= self.cols {
            self.cursor_x = self.cols - 1;
            self.wrap_pending = true;
        } else {
            self.cursor_x = x + width;
        }
    }

    /// Handles one escape sequence at the start of `data`. Returns how
    /// many bytes it used, or `None` when more bytes are needed.
    fn escape(&mut self, data: &[u8]) -> Option<usize> {
        if data.len() < 2 {
            return None;
        }
        match data[1] {
            b'[' => self.csi(data),
            b']' => self.osc(data),
            b'(' | b')' | b'*' | b'+' | b'#' => {
                if data.len() < 3 {
                    None
                } else {
                    Some(3)
                }
            }
            b'7' => {
                self.saved = Some((self.cursor_x, self.cursor_y, self.attrs));
                Some(2)
            }
            b'8' => {
                if let Some((x, y, attrs)) = self.saved {
                    self.cursor_x = x.min(self.cols - 1);
                    self.cursor_y = y.min(self.rows - 1);
                    self.attrs = attrs;
                }
                Some(2)
            }
            b'D' => {
                self.line_feed();
                Some(2)
            }
            b'E' => {
                self.cursor_x = 0;
                self.line_feed();
                Some(2)
            }
            b'M' => {
                if self.cursor_y == self.scroll_top {
                    self.scroll_down(1);
                } else {
                    self.cursor_y = self.cursor_y.saturating_sub(1);
                }
                Some(2)
            }
            b'c' => {
                self.clear_all();
                self.attrs = Attrs::default();
                self.scroll_top = 0;
                self.scroll_bottom = self.rows - 1;
                Some(2)
            }
            _ => Some(2),
        }
    }

    fn osc(&mut self, data: &[u8]) -> Option<usize> {
        // Ends at BEL or ESC \ . Cap the wait so a broken sequence
        // cannot swallow the rest of the output forever.
        let mut i = 2;
        while i < data.len() && i < 4096 {
            if data[i] == 0x07 {
                self.osc_done(&data[2..i]);
                return Some(i + 1);
            }
            if data[i] == 0x1b && i + 1 < data.len() && data[i + 1] == b'\\' {
                self.osc_done(&data[2..i]);
                return Some(i + 2);
            }
            i += 1;
        }
        if data.len() >= 4096 {
            return Some(2);
        }
        None
    }

    fn osc_done(&mut self, body: &[u8]) {
        let text = String::from_utf8_lossy(body);
        if let Some((code, rest)) = text.split_once(';') {
            if code == "0" || code == "2" {
                self.title = Some(rest.to_string());
            }
        }
    }

    fn csi(&mut self, data: &[u8]) -> Option<usize> {
        let mut i = 2;
        while i < data.len() && (0x30..=0x3f).contains(&data[i]) {
            i += 1;
        }
        let params_end = i;
        while i < data.len() && (0x20..=0x2f).contains(&data[i]) {
            i += 1;
        }
        if i >= data.len() {
            return if data.len() > 64 { Some(2) } else { None };
        }
        let final_byte = data[i];
        if !(0x40..=0x7e).contains(&final_byte) {
            return Some(i);
        }
        let raw = String::from_utf8_lossy(&data[2..params_end]).into_owned();
        let private = raw.starts_with('?');
        let params: Vec<i64> = raw
            .trim_start_matches('?')
            .split(';')
            .map(|p| p.parse().unwrap_or(0))
            .collect();
        let arg = |n: usize, default: i64| -> i64 {
            match params.get(n) {
                Some(&v) if v != 0 => v,
                _ => default,
            }
        };
        self.wrap_pending = false;
        match final_byte {
            b'A' => self.cursor_y = self.cursor_y.saturating_sub(arg(0, 1) as usize),
            b'B' | b'e' => self.cursor_y = (self.cursor_y + arg(0, 1) as usize).min(self.rows - 1),
            b'C' | b'a' => self.cursor_x = (self.cursor_x + arg(0, 1) as usize).min(self.cols - 1),
            b'D' => self.cursor_x = self.cursor_x.saturating_sub(arg(0, 1) as usize),
            b'E' => {
                self.cursor_y = (self.cursor_y + arg(0, 1) as usize).min(self.rows - 1);
                self.cursor_x = 0;
            }
            b'F' => {
                self.cursor_y = self.cursor_y.saturating_sub(arg(0, 1) as usize);
                self.cursor_x = 0;
            }
            b'G' | b'`' => {
                self.cursor_x = (arg(0, 1) as usize).saturating_sub(1).min(self.cols - 1)
            }
            b'H' | b'f' => {
                self.cursor_y = (arg(0, 1) as usize).saturating_sub(1).min(self.rows - 1);
                self.cursor_x = (arg(1, 1) as usize).saturating_sub(1).min(self.cols - 1);
            }
            b'd' => self.cursor_y = (arg(0, 1) as usize).saturating_sub(1).min(self.rows - 1),
            b'J' => match params.first().copied().unwrap_or(0) {
                0 => {
                    self.erase_in_line(0);
                    for y in self.cursor_y + 1..self.rows {
                        self.screen[y] = vec![Cell::default(); self.cols];
                    }
                }
                1 => {
                    self.erase_in_line(1);
                    for y in 0..self.cursor_y {
                        self.screen[y] = vec![Cell::default(); self.cols];
                    }
                }
                2 => {
                    self.screen = vec![vec![Cell::default(); self.cols]; self.rows];
                }
                3 => {
                    self.scrollback.clear();
                    self.screen = vec![vec![Cell::default(); self.cols]; self.rows];
                }
                _ => {}
            },
            b'K' => self.erase_in_line(params.first().copied().unwrap_or(0)),
            b'X' => {
                let count = arg(0, 1) as usize;
                for x in self.cursor_x..(self.cursor_x + count).min(self.cols) {
                    self.screen[self.cursor_y][x] = Cell::default();
                }
            }
            b'P' => {
                let count = arg(0, 1) as usize;
                let row = &mut self.screen[self.cursor_y];
                for _ in 0..count {
                    if self.cursor_x < row.len() {
                        row.remove(self.cursor_x);
                        row.push(Cell::default());
                    }
                }
            }
            b'@' => {
                let count = arg(0, 1) as usize;
                let row = &mut self.screen[self.cursor_y];
                for _ in 0..count {
                    row.insert(self.cursor_x, Cell::default());
                    row.truncate(self.cols);
                }
            }
            b'L' => {
                let count = arg(0, 1) as usize;
                if (self.scroll_top..=self.scroll_bottom).contains(&self.cursor_y) {
                    for _ in 0..count {
                        self.screen.remove(self.scroll_bottom);
                        self.screen
                            .insert(self.cursor_y, vec![Cell::default(); self.cols]);
                    }
                }
            }
            b'M' => {
                let count = arg(0, 1) as usize;
                if (self.scroll_top..=self.scroll_bottom).contains(&self.cursor_y) {
                    for _ in 0..count {
                        self.screen.remove(self.cursor_y);
                        self.screen
                            .insert(self.scroll_bottom, vec![Cell::default(); self.cols]);
                    }
                }
            }
            b'S' => self.scroll_up(arg(0, 1) as usize),
            b'T' => self.scroll_down(arg(0, 1) as usize),
            b'r' => {
                let top = (arg(0, 1) as usize).saturating_sub(1);
                let bottom = (arg(1, self.rows as i64) as usize).saturating_sub(1);
                if top < bottom && bottom < self.rows {
                    self.scroll_top = top;
                    self.scroll_bottom = bottom;
                } else {
                    self.scroll_top = 0;
                    self.scroll_bottom = self.rows - 1;
                }
                self.cursor_x = 0;
                self.cursor_y = 0;
            }
            b's' => self.saved = Some((self.cursor_x, self.cursor_y, self.attrs)),
            b'u' => {
                if let Some((x, y, attrs)) = self.saved {
                    self.cursor_x = x.min(self.cols - 1);
                    self.cursor_y = y.min(self.rows - 1);
                    self.attrs = attrs;
                }
            }
            b'm' => self.sgr(&params),
            b'h' | b'l' => {
                let on = final_byte == b'h';
                for &p in &params {
                    match (private, p) {
                        (true, 25) => self.cursor_visible = on,
                        (true, 47) | (true, 1047) | (true, 1049) => {
                            if on && self.alt_saved.is_none() {
                                let main = std::mem::replace(
                                    &mut self.screen,
                                    vec![vec![Cell::default(); self.cols]; self.rows],
                                );
                                self.alt_saved = Some((main, self.cursor_x, self.cursor_y));
                                if p == 1049 {
                                    self.cursor_x = 0;
                                    self.cursor_y = 0;
                                }
                            } else if !on {
                                if let Some((main, x, y)) = self.alt_saved.take() {
                                    self.screen = main;
                                    self.cursor_x = x.min(self.cols - 1);
                                    self.cursor_y = y.min(self.rows - 1);
                                }
                            }
                        }
                        (false, 4) => self.insert_mode = on,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Some(i + 1)
    }

    fn erase_in_line(&mut self, mode: i64) {
        let (from, to) = match mode {
            1 => (0, self.cursor_x + 1),
            2 => (0, self.cols),
            _ => (self.cursor_x, self.cols),
        };
        for x in from..to.min(self.cols) {
            self.screen[self.cursor_y][x] = Cell::default();
        }
    }

    fn sgr(&mut self, params: &[i64]) {
        let params: &[i64] = if params.is_empty() { &[0] } else { params };
        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => self.attrs = Attrs::default(),
                1 => self.attrs.bold = true,
                2 => self.attrs.dim = true,
                3 => self.attrs.italic = true,
                4 => self.attrs.underline = true,
                7 => self.attrs.inverse = true,
                22 => {
                    self.attrs.bold = false;
                    self.attrs.dim = false;
                }
                23 => self.attrs.italic = false,
                24 => self.attrs.underline = false,
                27 => self.attrs.inverse = false,
                30..=37 => self.attrs.fg = Colour::Indexed((params[i] - 30) as u8),
                38 => {
                    if let Some((colour, used)) = extended_colour(&params[i + 1..]) {
                        self.attrs.fg = colour;
                        i += used;
                    }
                }
                39 => self.attrs.fg = Colour::Default,
                40..=47 => self.attrs.bg = Colour::Indexed((params[i] - 40) as u8),
                48 => {
                    if let Some((colour, used)) = extended_colour(&params[i + 1..]) {
                        self.attrs.bg = colour;
                        i += used;
                    }
                }
                49 => self.attrs.bg = Colour::Default,
                90..=97 => self.attrs.fg = Colour::Indexed((params[i] - 90 + 8) as u8),
                100..=107 => self.attrs.bg = Colour::Indexed((params[i] - 100 + 8) as u8),
                _ => {}
            }
            i += 1;
        }
    }
}

fn extended_colour(params: &[i64]) -> Option<(Colour, usize)> {
    match params {
        [5, n, ..] => Some((Colour::Indexed((*n).clamp(0, 255) as u8), 2)),
        [2, r, g, b, ..] => Some((
            Colour::Rgb(
                (*r).clamp(0, 255) as u8,
                (*g).clamp(0, 255) as u8,
                (*b).clamp(0, 255) as u8,
            ),
            4,
        )),
        _ => None,
    }
}

/// The RGB value of a palette colour, for painting. `dark` picks the
/// palette that reads well on a dark or a light background.
pub fn palette_rgb(index: u8, dark: bool) -> (u8, u8, u8) {
    const DARK: [(u8, u8, u8); 16] = [
        (12, 12, 12),
        (197, 15, 31),
        (19, 161, 14),
        (193, 156, 0),
        (0, 55, 218),
        (136, 23, 152),
        (58, 150, 221),
        (204, 204, 204),
        (118, 118, 118),
        (231, 72, 86),
        (22, 198, 12),
        (249, 241, 165),
        (59, 120, 255),
        (180, 0, 158),
        (97, 214, 214),
        (242, 242, 242),
    ];
    const LIGHT: [(u8, u8, u8); 16] = [
        (12, 12, 12),
        (197, 15, 31),
        (19, 161, 14),
        (140, 110, 0),
        (0, 55, 218),
        (136, 23, 152),
        (0, 120, 160),
        (90, 90, 90),
        (118, 118, 118),
        (200, 40, 55),
        (10, 140, 10),
        (150, 120, 0),
        (30, 90, 220),
        (150, 0, 130),
        (0, 130, 150),
        (40, 40, 40),
    ];
    if index < 16 {
        return if dark {
            DARK[index as usize]
        } else {
            LIGHT[index as usize]
        };
    }
    if index >= 232 {
        let v = 8 + (index - 232) * 10;
        return (v, v, v);
    }
    let n = index - 16;
    let step = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
    (step(n / 36), step((n / 6) % 6), step(n % 6))
}

/// Removes escape sequences from text (for prompts shown as plain text).
pub fn strip_escapes(text: &str) -> String {
    let mut grid = Grid::new(500, 3);
    // Feed line by line so long prompts are not cut by wrapping.
    let mut out = String::new();
    for part in text.split('\n') {
        grid.clear_all();
        grid.feed(part);
        out.push_str(&grid.line_text(0));
        out.push('\n');
    }
    out.trim_end_matches('\n').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_and_newlines() {
        let mut g = Grid::new(20, 4);
        g.feed("hello\r\nworld\r\nthird");
        assert_eq!(g.line_text(0), "hello");
        assert_eq!(g.line_text(1), "world");
        assert_eq!(g.line_text(2), "third");
        assert_eq!((g.cursor_x, g.cursor_y), (5, 2));
    }

    #[test]
    fn colours_and_styles_are_kept() {
        let mut g = Grid::new(20, 4);
        g.feed("\x1b[1;38;5;81mA\x1b[38;2;10;20;30mB\x1b[0mC");
        let row = g.line(0).unwrap();
        assert_eq!(row[0].fg, Colour::Indexed(81));
        assert!(row[0].bold);
        assert_eq!(row[1].fg, Colour::Rgb(10, 20, 30));
        assert_eq!(row[2].fg, Colour::Default);
        assert!(!row[2].bold);
    }

    #[test]
    fn scrolling_moves_lines_to_scrollback() {
        let mut g = Grid::new(10, 3);
        g.feed("one\r\ntwo\r\nthree\r\nfour\r\nfive");
        assert_eq!(g.line_text(0), "one");
        assert_eq!(g.line_text(1), "two");
        assert_eq!(g.line_text(4), "five");
        assert_eq!(g.total_lines(), 5);
    }

    #[test]
    fn clear_sequences() {
        let mut g = Grid::new(20, 4);
        g.feed("old text\r\nmore\r\n\x1b[2J\x1b[3J\x1b[Hnew");
        assert_eq!(g.total_lines(), 1);
        assert_eq!(g.line_text(0), "new");
        assert!(g.scrollback.is_empty());
    }

    #[test]
    fn cursor_moves_and_erase() {
        let mut g = Grid::new(20, 4);
        g.feed("abcdef\r\x1b[3CXY\x1b[K");
        assert_eq!(g.line_text(0), "abcXY");
        g.feed("\x1b[2;5Hhi");
        assert_eq!(g.line_text(1), "    hi");
    }

    #[test]
    fn wrapping_and_wide_characters() {
        let mut g = Grid::new(10, 4);
        g.feed("0123456789AB");
        assert_eq!(g.line_text(0), "0123456789");
        assert_eq!(g.line_text(1), "AB");
        let mut g = Grid::new(10, 4);
        g.feed("a\u{4e16}b");
        assert_eq!(g.line_text(0), "a\u{4e16}b");
        assert!(g.line(0).unwrap()[2].wide_tail);
    }

    #[test]
    fn alternate_screen_restores_the_main_one() {
        let mut g = Grid::new(20, 4);
        g.feed("main text\x1b[?1049hfull screen\x1b[?1049l");
        assert_eq!(g.line_text(0), "main text");
    }

    #[test]
    fn split_sequences_and_utf8_are_held() {
        let mut g = Grid::new(20, 4);
        g.feed_bytes(b"\x1b[38;5;");
        g.feed_bytes(b"81mX");
        assert_eq!(g.line(0).unwrap()[0].fg, Colour::Indexed(81));
        let bytes = "caf\u{e9}".as_bytes();
        g.feed_bytes(&bytes[..4]);
        g.feed_bytes(&bytes[4..]);
        assert_eq!(g.line_text(0), "Xcaf\u{e9}");
    }

    #[test]
    fn find_and_resize() {
        let mut g = Grid::new(20, 3);
        g.feed("Alpha\r\nbeta\r\nALPHABET");
        assert_eq!(g.find_lines("alpha"), vec![0, 2]);
        g.resize(10, 2);
        assert_eq!(g.cols, 10);
        assert!(g.line_text(g.total_lines() - 1).contains("ALPHABET"));
    }

    #[test]
    fn strip_escapes_leaves_plain_text() {
        assert_eq!(strip_escapes("\x1b[38;5;81mname\x1b[0m > "), "name >");
    }
}
