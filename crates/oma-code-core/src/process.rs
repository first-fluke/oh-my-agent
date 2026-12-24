//! Programs that live for one question.
//!
//! This is the first half: a program ends when its [`Process`] is dropped. The watch over memory and
//! time, the share of the computer's memory, and the end of a program whose owner was killed follow
//! behind the same interface.

use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::{Reason, Refusal};

/// A program that runs for a question, and the two pipes to it.
///
/// Whoever reads and writes in one thread must not write more than a pipe holds while the program
/// itself waits to be read. A thread that only reads avoids this.
#[derive(Debug)]
pub struct Started {
    pub process: Process,
    pub input: ChildStdin,
    pub output: ChildStdout,
}

/// Dropping it ends the program.
#[derive(Debug)]
pub struct Process {
    child: Child,
}

impl Process {
    pub fn id(&self) -> u32 {
        self.child.id()
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // It fails only when the program is over already, and then there is nothing to end.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) fn start(mut command: Command, _usual_mb: u32) -> Result<Started, Refusal> {
    let name = command.get_program().to_string_lossy().into_owned();
    let failed = |why: &str| {
        Refusal::new(
            Reason::EngineFailed,
            format!("`{name}` does not start: {why}"),
        )
    };
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| failed(&error.to_string()))?;
    let (input, output) = (child.stdin.take(), child.stdout.take());
    let process = Process { child };
    match (input, output) {
        (Some(input), Some(output)) => Ok(Started {
            process,
            input,
            output,
        }),
        _ => Err(failed("it has no pipes")),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;
    use crate::testing::Project;

    /// A program that is on every system and copies its input to its output.
    fn copy() -> Command {
        if cfg!(windows) {
            let mut command = Command::new("findstr");
            command.arg("^");
            command
        } else {
            Command::new("cat")
        }
    }

    #[test]
    fn a_program_answers_over_its_pipes() {
        let project = Project::new(&[]);
        let mut started = project.context().start(copy(), 1).unwrap();
        started.input.write_all(b"one\n").unwrap();
        drop(started.input);
        let mut answer = String::new();
        started.output.read_to_string(&mut answer).unwrap();
        assert_eq!(answer.trim_end(), "one");
    }

    #[test]
    fn a_program_ends_when_it_is_dropped() {
        let project = Project::new(&[]);
        let mut started = project.context().start(copy(), 1).unwrap();
        drop(started.process);
        // Its input is still open, so it would go on; its output ends only because it is gone.
        let mut rest = Vec::new();
        started.output.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"");
        assert!(started.input.write_all(&[b'x'; 1 << 20]).is_err());
    }

    #[test]
    fn a_program_that_does_not_exist() {
        let project = Project::new(&[]);
        let nothing = Command::new("oma-code-no-such-program");
        let refusal = project.context().start(nothing, 1).err().unwrap();
        assert_eq!(refusal.reason, Reason::EngineFailed);
        assert!(refusal.message.contains("oma-code-no-such-program"));
    }
}
