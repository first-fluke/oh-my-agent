//! Answer installed foreground hooks with no state changes.
//! Keep this ahead of compiler setup: the CLI must get the host's environment.

mod config;
mod edit;
mod guards;
mod quiet;
mod session;

use std::ffi::OsString;
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// A host may leave its pipe open. Use the same budget as readAllStdin in run.ts.
/// Keep only a small payload for inspection. Larger ones go straight through.
const WAIT: Duration = Duration::from_secs(2);
const LIMIT: usize = 256 * 1024;

/// The wrapper can run Node itself on 2 (also the unknown-command exit of
/// older versions). Once we take stdin, never ask it to replay an event.
pub fn run(args: &[OsString]) -> ExitCode {
    let [node, cli, hook, words @ ..] = args else {
        return ExitCode::from(2);
    };
    if !Path::new(node).is_absolute() || !Path::new(cli).is_absolute() || hook != "hook" {
        return ExitCode::from(2);
    }
    // Git Bash can run a shell shim named node. CreateProcess cannot.
    // Leave that choice to the wrapper before consuming any of the pipe.
    #[cfg(windows)]
    if !Path::new(node).with_extension("exe").is_file()
        || Path::new(node)
            .extension()
            .is_some_and(|ext| !ext.eq_ignore_ascii_case(std::ffi::OsStr::new("exe")))
    {
        return ExitCode::from(2);
    }
    let mut command = Command::new(node);
    command.args(&args[1..]);
    let candidate = quiet::Call::new(Path::new(cli), words);
    if let Some(call) = candidate
        && !io::stdin().is_terminal()
    {
        return inspect(command, call).unwrap_or_else(|error| {
            eprintln!("oma-code hook: {error}");
            ExitCode::FAILURE
        });
    }
    // No inspection: leave even the pipe to Node.
    match oma_code_core::spawn(&mut command) {
        Ok(mut child) => {
            let _ = child.wait();
            ExitCode::SUCCESS
        }
        Err(_) => ExitCode::from(2),
    }
}

fn inspect(mut command: Command, call: quiet::Call) -> io::Result<ExitCode> {
    let (send, receive) = mpsc::sync_channel(1);
    let reader = std::thread::Builder::new().spawn(move || {
        let mut input = io::stdin().lock();
        loop {
            let mut chunk = vec![0; 16 * 1024];
            let n = match input.read(&mut chunk) {
                Ok(n) => n,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            };
            chunk.truncate(n);
            if send.send(chunk).is_err() || n == 0 {
                break;
            }
        }
    });
    if reader.is_err() {
        return Ok(ExitCode::from(2));
    }
    let until = Instant::now() + WAIT;
    let mut bytes = Vec::new();
    let mut finished = false;
    while bytes.len() <= LIMIT {
        let Ok(chunk) = receive.recv_timeout(until.saturating_duration_since(Instant::now()))
        else {
            break;
        };
        if chunk.is_empty() {
            if let Some(output) = call.answer(&bytes) {
                io::stdout().write_all(output.as_bytes())?;
                return Ok(ExitCode::SUCCESS);
            }
            finished = true;
            break;
        }
        bytes.extend(chunk);
    }
    let mut child = oma_code_core::spawn(command.stdin(Stdio::piped()))?;
    if let Some(mut input) = child.stdin.take()
        && input.write_all(&bytes).is_ok()
        && !finished
    {
        while let Ok(chunk) = receive.recv_timeout(until.saturating_duration_since(Instant::now()))
        {
            if chunk.is_empty() || input.write_all(&chunk).is_err() {
                break;
            }
        }
    }
    child.wait()?;
    // The wrapper ignores the CLI's exit code. In particular its 2 must
    // not start the CLI a second time.
    Ok(ExitCode::SUCCESS)
}
