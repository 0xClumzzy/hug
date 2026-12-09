//! Terminal styling: colors, banner, spinner, footer.

use std::io::{IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const RESET: &str = "\x1b[0m";

pub const PINK: (u8, u8, u8) = (255, 143, 171);
pub const LAVENDER: (u8, u8, u8) = (196, 181, 253);
pub const RED: (u8, u8, u8) = (255, 99, 99);

fn rgb(color: (u8, u8, u8)) -> String {
    format!("\x1b[38;2;{};{};{}m", color.0, color.1, color.2)
}

fn supports_color() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var("TERM").is_ok_and(|term| term == "dumb") {
        return false;
    }
    std::io::stdout().is_terminal() || std::io::stderr().is_terminal()
}

pub fn color() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(supports_color)
}

pub fn paint(text: &str, rgb_color: (u8, u8, u8)) -> String {
    if color() {
        format!("{}{text}{RESET}", rgb(rgb_color))
    } else {
        text.to_string()
    }
}

pub fn dim(text: &str) -> String {
    if color() {
        format!("\x1b[2m{text}{RESET}")
    } else {
        text.to_string()
    }
}

pub fn bold(text: &str) -> String {
    if color() {
        format!("\x1b[1m{text}{RESET}")
    } else {
        text.to_string()
    }
}

/// Softly blend one color into another across the characters of `text`.
pub fn gradient(text: &str, from: (u8, u8, u8), to: (u8, u8, u8)) -> String {
    if !color() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let span = chars.len().saturating_sub(1).max(1) as f32;
    let mut out = String::new();
    for (i, ch) in chars.iter().enumerate() {
        let t = i as f32 / span;
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        out.push_str(&format!(
            "\x1b[38;2;{};{};{}m{ch}",
            mix(from.0, to.0),
            mix(from.1, to.1),
            mix(from.2, to.2)
        ));
    }
    out.push_str(RESET);
    out
}

pub fn banner() {
    eprintln!();
    eprintln!("  {} {}", paint("♡", PINK), gradient("hug", PINK, LAVENDER));
    eprintln!("    {}", dim("a soft place for hard questions"));
    eprintln!("    {}", dim(":help for commands · ctrl-d to leave"));
    eprintln!();
}

pub fn farewell() {
    eprintln!(
        "  {} {}",
        paint("♡", PINK),
        dim("bye · take care of yourself")
    );
}

pub fn prompt(raw: &str) -> String {
    if !color() {
        return raw.to_string();
    }
    raw.replace('❯', &paint("❯", PINK))
}

pub fn note(message: &str) {
    eprintln!("  {}", dim(message));
}

pub fn error(message: &str) {
    for (i, line) in message.lines().enumerate() {
        if i == 0 {
            eprintln!("  {} {}", paint("✖", RED), line);
        } else {
            eprintln!("    {line}");
        }
    }
}

pub fn help() {
    eprintln!("  {}", dim("commands"));
    for (cmd, desc) in [
        (":help", "show this"),
        (":new", "start a fresh conversation"),
        (":model <id>", "switch model (provider/model)"),
        (":agent <name>", "switch agent"),
        (":clear", "clear the screen"),
        ("exit", "leave (or ctrl-d)"),
    ] {
        let padded = format!("{cmd:<14}");
        eprintln!("    {} {}", paint(&padded, LAVENDER), dim(desc));
    }
    eprintln!();
}

pub fn footer(elapsed: Duration, model: Option<&str>, code: i32) {
    if !std::io::stderr().is_terminal() {
        return;
    }
    let secs = elapsed.as_secs_f64();
    let time = if secs < 10.0 {
        format!("{secs:.2}s")
    } else {
        format!("{secs:.1}s")
    };
    let mut parts = vec!["opencode".to_string(), time];
    if code != 0 {
        parts.push(format!("exit {code}"));
    }
    if let Some(model) = model {
        parts.insert(0, model.to_string());
    }
    let icon = if code == 0 {
        paint("♡", PINK)
    } else {
        paint("✖", RED)
    };
    eprintln!("\n  {icon} {}", dim(&parts.join(" · ")));
}

/// A tiny heartbeat spinner drawn on stderr.
pub struct Spinner {
    active: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Spinner {
    pub fn start(label: &'static str) -> Self {
        let active = Arc::new(AtomicBool::new(true));
        let handle = if std::io::stderr().is_terminal() {
            let flag = Arc::clone(&active);
            Some(thread::spawn(move || {
                let frames = ["♡", "♥", "♥", "♡"];
                let mut i = 0usize;
                let mut err = std::io::stderr();
                while flag.load(Ordering::Relaxed) {
                    let frame = paint(frames[i % frames.len()], PINK);
                    let _ = write!(err, "\r\x1b[2K  {frame} {}", dim(label));
                    let _ = err.flush();
                    thread::sleep(Duration::from_millis(160));
                    i += 1;
                }
                let _ = write!(err, "\r\x1b[2K");
                let _ = err.flush();
            }))
        } else {
            None
        };
        Self { active, handle }
    }

    pub fn stop(&mut self) {
        self.active.store(false, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        self.stop();
    }
}
