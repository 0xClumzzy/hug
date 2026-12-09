//! The opencode backend: hug borrows opencode's brain.

use std::io::{BufReader, IsTerminal, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

use anyhow::{Context, Result};

use crate::cli::Cli;
use crate::render::MarkdownStream;
use crate::ui;

pub fn ensure_available() -> Result<()> {
    if which("opencode").is_none() {
        anyhow::bail!(
            "opencode not found on PATH\nhug uses opencode as its brain. install it from https://opencode.ai"
        );
    }
    Ok(())
}

fn which(cmd: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(cmd))
        .find(|candidate| candidate.is_file())
}

fn command(cli: &Cli, question: &str) -> Command {
    let mut cmd = Command::new("opencode");
    cmd.arg("run");
    if let Some(model) = &cli.model {
        cmd.args(["--model", model]);
    }
    if let Some(agent) = &cli.agent {
        cmd.args(["--agent", agent]);
    }
    if cli.continue_session {
        cmd.arg("--continue");
    }
    if cli.auto {
        cmd.arg("--auto");
    }
    if question.starts_with('-') {
        cmd.arg("--");
    }
    cmd.arg(question);
    cmd
}

/// Ask opencode a question, streaming the answer to stdout.
/// Returns opencode's exit code.
pub fn ask(cli: &Cli, question: &str) -> Result<i32> {
    if cli.raw {
        let status = command(cli, question)
            .stdin(Stdio::inherit())
            .status()
            .context("failed to run opencode")?;
        return Ok(status.code().unwrap_or(1));
    }

    let started = Instant::now();
    let mut cmd = command(cli, question);
    cmd.stdin(if std::io::stdin().is_terminal() {
        Stdio::inherit()
    } else {
        Stdio::null()
    });
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().context("failed to start opencode")?;
    let mut spinner = ui::Spinner::start("thinking");

    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");
    let stderr_reader = std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = BufReader::new(stderr).read_to_string(&mut buf);
        buf
    });

    let mut reader = BufReader::new(stdout);
    let pretty = std::io::stdout().is_terminal() && ui::color();
    let mut renderer = MarkdownStream::new(std::io::stdout(), pretty);
    let mut buf = [0u8; 8192];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        spinner.stop();
        renderer.write(&buf[..n])?;
    }
    spinner.stop();
    renderer.finish()?;

    let status = child.wait()?;
    let stderr_text = stderr_reader.join().unwrap_or_default();
    let code = status.code().unwrap_or(1);

    if code != 0 && !stderr_text.trim().is_empty() {
        eprint!("{stderr_text}");
        if !stderr_text.ends_with('\n') {
            eprintln!();
        }
    } else if std::env::var_os("HUG_DEBUG").is_some() && !stderr_text.trim().is_empty() {
        eprint!("{stderr_text}");
    }

    if !cli.quiet {
        ui::footer(started.elapsed(), cli.model.as_deref(), code);
    }
    Ok(code)
}
