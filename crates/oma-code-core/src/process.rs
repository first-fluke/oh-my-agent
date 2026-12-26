//! Programs that live for one question.
//!
//! A program ends with its [`Process`], and also when oma-code itself ends in whatever way; so does
//! everything that it starts. A thread watches each program and ends it at a limit of the question.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::limits::Bounds;
use crate::memory::{Budget, Share};
use crate::system::{self, Group};
use crate::{MemoryStatus, Reason, Refusal};

/// So long lies between two looks at a program.
pub(crate) const LOOK: Duration = Duration::from_millis(50);

/// Whoever finds the output of a program closed waits at most so long to learn why. On a busy computer it can take a while
/// until the system says how a program ended.
const PATIENCE: Duration = Duration::from_secs(5);

/// So many bytes are kept from the beginning of what a program complains, and as many from the end.
const KEPT: usize = 1000;

/// Starts a program that belongs to no question, like `oma-code` itself for one question of its server.
/// [`Context::start`](crate::Context::start) is for all others. This does not wait and does not look after
/// the program; it only takes care that no other program gets the pipes of this one.
///
/// # Errors
/// The system cannot start it.
pub fn spawn(command: &mut Command) -> io::Result<Child> {
    system::spawn(command)
}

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

/// Dropping it ends the program and everything that it started.
#[derive(Debug)]
pub struct Process {
    name: String,
    id: u32,
    group: Arc<Group>,
    memory: Memory,
    bounds: Bounds,
    end: Arc<OnceLock<End>>,
    /// The watch notices when this is gone.
    _owner: Sender<()>,
    /// See [`Programs::running`].
    _running: Arc<()>,
}

impl Process {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// Memory for a step that needs more than the program was started for. This never waits. `false`: too
    /// little is left, or others wait for it. Then it is fair to drop this program and to start a new one,
    /// which waits for its turn. A program that grows without this is not ended for it, as long as it keeps
    /// to the limit of the question.
    pub fn reserve(&self, usual_mb: u32) -> bool {
        self.memory.enlarge(usual_mb)
    }

    /// Does the program get along with the memory that all questions share? `false`: it uses more than its part, and
    /// nothing is left for a larger one. Whoever can do the rest of the work with a new one does everybody a favour then.
    pub fn fits(&self) -> bool {
        self.memory.uses.load(Ordering::Relaxed) <= self.memory.share().mb()
            || self.memory.budget.is_none()
    }

    /// Why the program answers no more: the limit at which it was ended, or how it ended by itself and what
    /// it said about that. For whoever finds a pipe to it closed.
    pub fn failure(&self) -> Refusal {
        let begin = Instant::now();
        loop {
            if let Err(refusal) = self.bounds.check() {
                return refusal;
            }
            if self.end.get().is_some() || begin.elapsed() > PATIENCE {
                break;
            }
            thread::sleep(LOOK / 10);
        }
        let name = &self.name;
        let message = match self.end.get() {
            Some(End { status, said }) => {
                let status = status.map_or_else(String::new, |status| format!(", {status}"));
                let said = if said.is_empty() {
                    said
                } else {
                    &format!(": {said}")
                };
                format!("`{name}` ended in the middle of the question{status}{said}")
            }
            None => format!("`{name}` closed its output in the middle of the question"),
        };
        Refusal::new(Reason::EngineFailed, message)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // The watch does the rest, so that nobody waits until the system has cleared the memory.
        self.group.end();
    }
}

/// How a program ended, and what it said on its error output.
#[derive(Debug)]
struct End {
    status: Option<ExitStatus>,
    said: String,
}

/// What a program has of the memory that all questions share.
#[derive(Debug, Clone)]
struct Memory {
    /// Nothing when this computer has no place for it. The limit of the question holds all the same.
    budget: Option<Arc<Budget>>,
    share: Arc<Mutex<Share>>,
    /// How much it has used the last time that somebody looked, in MB.
    uses: Arc<AtomicU32>,
}

impl Memory {
    fn share(&self) -> MutexGuard<'_, Share> {
        lock(&self.share)
    }

    fn enlarge(&self, mb: u32) -> bool {
        let budget = self.budget.as_ref();
        budget.is_none_or(|budget| budget.enlarge(&mut self.share(), mb))
    }

    /// Whoever has this share uses so much now.
    fn keep_up(&self, mb: u32) {
        // With some room, because every step costs an open file. When there is none, the bare need counts.
        if mb > self.share().mb() && !self.enlarge(mb + mb / 4 + 25) {
            self.enlarge(mb);
        }
        self.uses.store(mb, Ordering::Relaxed);
    }
}

/// What this process does itself for a question, with its part of the memory. Dropping it gives that back.
#[derive(Debug)]
pub struct OwnWork {
    own: Arc<Mutex<Option<Memory>>>,
    memory: Memory,
    /// See [`Programs::running`].
    _running: Arc<()>,
}

impl OwnWork {
    /// Memory for a step that needs more than the work was begun for, see [`Process::reserve`].
    pub fn reserve(&self, usual_mb: u32) -> bool {
        self.memory.enlarge(usual_mb)
    }
}

impl Drop for OwnWork {
    fn drop(&mut self) {
        *lock(&self.own) = None;
        *self.memory.share() = Share::default();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// All programs of one question.
#[derive(Debug, Default)]
pub(crate) struct Programs {
    budget: OnceLock<Option<Arc<Budget>>>,
    /// Each program that runs has a copy, and so has our own work.
    running: Arc<()>,
    /// What this process has of the memory while it works itself.
    own: Arc<Mutex<Option<Memory>>>,
    watches: Mutex<Vec<JoinHandle<()>>>,
}

impl Programs {
    /// They share their memory with nobody but those who use the same folder.
    #[cfg(test)]
    pub fn of(budget: Budget) -> Self {
        Self {
            budget: Some(Arc::new(budget)).into(),
            ..Self::default()
        }
    }

    fn budget(&self) -> Option<Arc<Budget>> {
        let budget = || Budget::of_this_computer().ok().map(Arc::new);
        self.budget.get_or_init(budget).clone()
    }

    /// What all questions on this computer use at the moment.
    pub fn memory(&self) -> MemoryStatus {
        let nothing = MemoryStatus {
            total_mb: 0,
            used_mb: 0,
        };
        self.budget().map_or(nothing, |budget| budget.status())
    }

    /// Memory for something with this `usual_mb`, and the mark that it is there.
    fn share(&self, usual_mb: u32, bounds: &Bounds) -> Result<(Memory, Arc<()>), Refusal> {
        bounds.check()?;
        let budget = self.budget();
        let running = self.running.clone();
        let share = match &budget {
            // Beside another program of this question nobody waits: two questions that hold memory and want
            // more could wait for each other. One of these copies is ours, one belongs to `self`.
            Some(budget) if Arc::strong_count(&running) == 2 => {
                budget.take(usual_mb, || bounds.check())?
            }
            _ => Share::default(),
        };
        let memory = Memory {
            budget,
            share: Arc::new(Mutex::new(share)),
            uses: Arc::default(),
        };
        memory.enlarge(usual_mb);
        Ok((memory, running))
    }

    /// See [`Context::work`](crate::Context::work).
    pub fn work(&self, usual_mb: u32, bounds: &Bounds) -> Result<OwnWork, Refusal> {
        let (memory, running) = self.share(usual_mb, bounds)?;
        *lock(&self.own) = Some(memory.clone());
        Ok(OwnWork {
            own: self.own.clone(),
            memory,
            _running: running,
        })
    }

    /// This process uses so much now. That counts as soon as it works itself.
    pub fn weigh(&self, mb: u32) {
        if let Some(memory) = &*lock(&self.own) {
            memory.keep_up(mb);
        }
    }

    pub fn start(
        &self,
        mut command: Command,
        usual_mb: u32,
        bounds: &Bounds,
    ) -> Result<Started, Refusal> {
        let (memory, running) = self.share(usual_mb, bounds)?;

        let name = Path::new(command.get_program()).file_stem();
        let name = name.unwrap_or_default().to_string_lossy().into_owned();
        let failed = |why: String| {
            let message = format!("`{name}` does not start: {why}");
            Refusal::new(Reason::EngineFailed, message)
        };
        command
            // Apps made with Electron set this to 0 for all that they start, and so for every agent in Orca or
            // VS Code. Then the allocator of macOS is slower, and `ty` needs up to a fifth more instructions.
            .env_remove("MallocNanoZone")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let started = Group::start(&mut command).map_err(|error| failed(error.to_string()));
        let (group, mut child) = started?;
        let group = Arc::new(group);
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(input), Some(output), Some(errors)) = pipes else {
            return Err(failed("it has no pipes".to_owned()));
        };
        let (owner, watched) = mpsc::channel();
        let process = Process {
            name: name.clone(),
            id: child.id(),
            group: group.clone(),
            memory: memory.clone(),
            bounds: bounds.clone(),
            end: Arc::default(),
            _owner: owner,
            _running: running,
        };
        let watch = Watch {
            name,
            child,
            group,
            memory,
            bounds: bounds.clone(),
            said: listen(errors),
            end: process.end.clone(),
            owner: watched,
        };
        let watch = thread::spawn(move || watch.run());
        let mut watches = lock(&self.watches);
        watches.push(watch);
        Ok(Started {
            process,
            input,
            output,
        })
    }

    /// May they go on when nobody waits for the answer any more? See [`Budget::may_stay`].
    pub fn may_stay(&self) -> bool {
        self.budget().is_none_or(|budget| budget.may_stay())
    }

    /// Waits until the system has cleared away every program that was dropped.
    pub fn wait(&self) {
        let mut watches = lock(&self.watches);
        for watch in watches.drain(..) {
            // One that panicked is over as well.
            let _ = watch.join();
        }
    }
}

/// Looks after one program from its start until it is gone.
struct Watch {
    name: String,
    child: Child,
    group: Arc<Group>,
    memory: Memory,
    bounds: Bounds,
    said: Receiver<String>,
    end: Arc<OnceLock<End>>,
    owner: Receiver<()>,
}

impl Watch {
    fn run(mut self) {
        loop {
            if let Err(refusal) = self.look() {
                // First the reason, then the end: whoever finds the pipe closed asks for it.
                self.bounds.end(refusal);
                break;
            }
            let runs = matches!(self.child.try_wait(), Ok(None));
            let wanted = || self.owner.recv_timeout(LOOK) == Err(RecvTimeoutError::Timeout);
            if !runs || !wanted() {
                break;
            }
        }
        // Also when the program ended by itself: what it has started would go on.
        self.group.end();
        let status = self.child.wait().ok();
        *self.memory.share() = Share::default();
        let said = self.said.recv_timeout(LOOK).unwrap_or_default();
        let _ = self.end.set(End { status, said });
    }

    fn look(&self) -> Result<(), Refusal> {
        self.bounds.check()?;
        let mb = u32::try_from(self.group.memory() / 1024 / 1024).unwrap_or(u32::MAX);
        let limit = self.bounds.limits().memory_mb;
        if mb > limit {
            let message = format!("`{}` needs more than {limit} MB", self.name);
            return Err(Refusal::new(Reason::MemoryLimit, message));
        }
        if self.bounds.is_answered() {
            // Others wait for an answer, and nobody waits for this program any more.
            *self.memory.share() = Share::default();
        } else {
            self.memory.keep_up(mb);
        }
        Ok(())
    }
}

/// Reads what a program complains, so that it never waits for a reader, and keeps the beginning and the end
/// of it. One that crashes says at first what happened, one that gives up says it at last.
fn listen(mut errors: ChildStderr) -> Receiver<String> {
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        let (mut said, mut left_out) = (Vec::new(), false);
        let mut buffer = [0; 4096];
        while let Ok(count @ 1..) = errors.read(&mut buffer) {
            said.extend_from_slice(&buffer[..count]);
            if said.len() > 2 * KEPT {
                left_out = true;
                said.drain(KEPT..said.len() - KEPT);
            }
        }
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        let said = if left_out {
            format!("{} […] {}", text(&said[..KEPT]), text(&said[KEPT..]))
        } else {
            text(&said)
        };
        // Nobody listens any more when the program was ended on purpose.
        let _ = tell.send(said);
    });
    told
}

#[cfg(test)]
mod tests;
