mod backend;
mod cli;
mod render;
mod repl;
mod ui;

use std::io::{IsTerminal, Read};
use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use crate::cli::Cli;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            ui::error(&format!("{err:#}"));
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<i32> {
    backend::ensure_available()?;

    let stdin_text = read_stdin_if_piped()?;
    let mut question = cli.question.join(" ");
    if !stdin_text.trim().is_empty() {
        question = if question.trim().is_empty() {
            stdin_text
        } else {
            format!("{question}\n\n{stdin_text}")
        };
    }

    if question.trim().is_empty() {
        if std::io::stdin().is_terminal() {
            repl::start(&cli)?;
            return Ok(0);
        }
        anyhow::bail!("no question provided (try `hug --help`)");
    }

    backend::ask(&cli, &question)
}

fn read_stdin_if_piped() -> Result<String> {
    if std::io::stdin().is_terminal() {
        return Ok(String::new());
    }
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf)?;
    Ok(buf.trim_end().to_string())
}
