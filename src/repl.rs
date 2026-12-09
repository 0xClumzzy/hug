//! Cozy chat mode: a small readline loop around the backend.

use std::borrow::Cow;
use std::path::PathBuf;

use anyhow::Result;
use rustyline::completion::Completer;
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{Config, Context, EditMode, Editor, Helper};

use crate::backend;
use crate::cli::Cli;
use crate::ui;

struct PromptHelper;

impl Completer for PromptHelper {
    type Candidate = String;
}

impl Hinter for PromptHelper {
    type Hint = String;

    fn hint(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> Option<String> {
        if line.is_empty() && pos == 0 {
            Some("  ask anything · :help for commands".to_string())
        } else {
            None
        }
    }
}

impl Highlighter for PromptHelper {
    fn highlight_prompt<'b, 's: 'b, 'p: 'b>(
        &'s self,
        prompt: &'p str,
        _default: bool,
    ) -> Cow<'b, str> {
        Cow::Owned(ui::prompt(prompt))
    }

    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Cow::Owned(ui::dim(hint))
    }
}

impl Validator for PromptHelper {}

impl Helper for PromptHelper {}

fn history_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        })?;
    Some(base.join("hug").join("history.txt"))
}

pub fn start(cli: &Cli) -> Result<()> {
    ui::banner();

    let config = Config::builder()
        .edit_mode(EditMode::Emacs)
        .auto_add_history(true)
        .build();
    let mut rl: Editor<PromptHelper, DefaultHistory> = Editor::with_config(config)?;
    rl.set_helper(Some(PromptHelper));

    let history = history_path();
    if let Some(path) = &history {
        let _ = rl.load_history(path);
    }

    let mut cli = cli.clone();
    let mut continue_session = cli.continue_session;

    loop {
        match rl.readline("  ❯ ") {
            Ok(line) => {
                let line = line.trim().to_string();
                if line.is_empty() {
                    continue;
                }
                match line.as_str() {
                    "exit" | "quit" | ":q" | ":quit" => break,
                    ":help" => {
                        ui::help();
                        continue;
                    }
                    ":new" => {
                        continue_session = false;
                        ui::note("starting a fresh conversation");
                        continue;
                    }
                    ":clear" => {
                        print!("\x1b[2J\x1b[H");
                        let _ = std::io::Write::flush(&mut std::io::stdout());
                        continue;
                    }
                    _ => {}
                }
                if let Some(model) = line.strip_prefix(":model ") {
                    cli.model = Some(model.trim().to_string());
                    ui::note(&format!("model → {}", model.trim()));
                    continue;
                }
                if let Some(agent) = line.strip_prefix(":agent ") {
                    cli.agent = Some(agent.trim().to_string());
                    ui::note(&format!("agent → {}", agent.trim()));
                    continue;
                }

                let mut turn = cli.clone();
                turn.continue_session = continue_session;
                match backend::ask(&turn, &line) {
                    Ok(0) => continue_session = true,
                    Ok(_) => {}
                    Err(err) => ui::error(&format!("{err:#}")),
                }
                println!();
            }
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => break,
            Err(err) => return Err(err.into()),
        }
    }

    if let Some(path) = &history {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = rl.save_history(path);
    }
    ui::farewell();
    Ok(())
}
