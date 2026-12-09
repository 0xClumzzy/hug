//! Streaming, terminal-friendly markdown rendering.
//!
//! The goal is beauty without breaking copy-paste: code text is never
//! re-indented or decorated with extra characters, only colored.

use std::io::{self, Write};

use crate::ui::{self, LAVENDER, PINK};

const RULE: usize = 46;
const CODE: (u8, u8, u8) = (214, 214, 222);
const MINT: (u8, u8, u8) = (168, 230, 207);

pub struct MarkdownStream<W: Write> {
    out: W,
    pending: Vec<u8>,
    code: Option<String>,
    enabled: bool,
}

impl<W: Write> MarkdownStream<W> {
    pub fn new(out: W, enabled: bool) -> Self {
        Self {
            out,
            pending: Vec::new(),
            code: None,
            enabled,
        }
    }

    pub fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        if !self.enabled {
            return self.out.write_all(bytes);
        }
        self.pending.extend_from_slice(bytes);
        while let Some(pos) = self.pending.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = self.pending.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line[..line.len() - 1]).into_owned();
            self.line(&text)?;
        }
        self.out.flush()
    }

    pub fn finish(&mut self) -> io::Result<()> {
        if self.enabled {
            if !self.pending.is_empty() {
                let text = String::from_utf8_lossy(&self.pending).into_owned();
                self.pending.clear();
                self.line(&text)?;
            }
            if self.code.is_some() {
                self.close_fence()?;
            }
        }
        self.out.flush()
    }

    fn line(&mut self, line: &str) -> io::Result<()> {
        let line = line.trim_end();
        let trimmed = line.trim_start();
        let indent = &line[..line.len() - trimmed.len()];

        if let Some(rest) = trimmed.strip_prefix("```") {
            if self.code.is_some() {
                return self.close_fence();
            }
            return self.open_fence(rest.trim());
        }

        if self.code.is_some() {
            // keep the code byte-for-byte, just give it a soft tint
            return writeln!(self.out, "{}", ui::paint(line, CODE));
        }

        if trimmed.is_empty() {
            return writeln!(self.out);
        }

        if trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&level) {
                let text = trimmed[level..].trim_start();
                let styled = if level == 1 {
                    ui::bold(&ui::paint(text, PINK))
                } else {
                    ui::bold(&ui::paint(text, LAVENDER))
                };
                return writeln!(self.out, "{indent}{styled}");
            }
        }

        if is_rule(trimmed) {
            return writeln!(self.out, "{indent}{}", ui::dim(&"─".repeat(RULE)));
        }

        if let Some(rest) = quote(trimmed) {
            return writeln!(
                self.out,
                "{indent}{} {}",
                ui::paint("│", LAVENDER),
                ui::dim(rest)
            );
        }

        for marker in ["- ", "* ", "+ "] {
            if let Some(rest) = trimmed.strip_prefix(marker) {
                return writeln!(
                    self.out,
                    "{indent}{} {}",
                    ui::paint("•", PINK),
                    inline(rest)
                );
            }
        }

        if let Some((number, rest)) = ordered_item(trimmed) {
            return writeln!(
                self.out,
                "{indent}{} {}",
                ui::paint(number, LAVENDER),
                inline(rest)
            );
        }

        writeln!(self.out, "{}", inline(line))
    }

    fn open_fence(&mut self, lang: &str) -> io::Result<()> {
        self.code = Some(lang.to_string());
        let label = if lang.is_empty() {
            String::new()
        } else {
            format!("─ {lang} ")
        };
        let dashes = RULE.saturating_sub(label.chars().count());
        let rule = format!("╭{label}{}", "─".repeat(dashes));
        writeln!(self.out, "{}", ui::paint(&rule, LAVENDER))
    }

    fn close_fence(&mut self) -> io::Result<()> {
        self.code = None;
        writeln!(
            self.out,
            "{}",
            ui::paint(&format!("╰{}", "─".repeat(RULE)), LAVENDER)
        )
    }
}

fn quote(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

fn ordered_item(line: &str) -> Option<(&str, &str)> {
    let digits = line.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let rest = line[digits..].strip_prefix(". ")?;
    Some((&line[..digits + 1], rest))
}

fn is_rule(line: &str) -> bool {
    let mut chars = line.chars().filter(|c| !c.is_whitespace());
    let Some(first) = chars.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '_') && chars.clone().count() >= 2 && chars.all(|c| c == first)
}

/// Style inline markdown (`code`, **bold**) without changing the visible text.
fn inline(text: &str) -> String {
    if !ui::color() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(ch) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
        {
            out.push_str(&ui::paint(&after[..end], MINT));
            rest = &after[end + 1..];
            continue;
        }
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**")
        {
            out.push_str(&ui::bold(&after[..end]));
            rest = &after[end + 2..];
            continue;
        }
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}
