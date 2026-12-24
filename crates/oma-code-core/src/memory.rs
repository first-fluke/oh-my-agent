//! The part of the computer's memory that all questions of a user share, whichever process asks them.
//!
//! Who takes some of it has a file and locks it, and the name of the file says how much it is. The system
//! opens the lock when its holder ends, in whatever way. So nobody has to clean up, and there is no process
//! that watches over the others. A file without a lock means nothing, and the next one removes it.
//!
//! Only the holder of the lock on `gate` takes memory. It waits there until others have given enough back.
//! Everybody else waits for the gate, in turn and without holding anything.

use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crate::{MemoryStatus, Reason, Refusal, system};

/// All questions together get one part in so many of the memory.
const PART: u64 = 16;

/// On a small computer they get this much all the same.
const LEAST_MB: u32 = 400;

/// So long lies between two looks at whether there is enough by now.
const PAUSE: Duration = Duration::from_millis(10);

#[derive(Debug)]
pub(crate) struct Budget {
    folder: PathBuf,
    total_mb: u32,
    /// See [`may_stay`](Self::may_stay).
    stays: OnceLock<Result<Locked, TryLockError>>,
}

/// What one program holds. It is given back when this is dropped.
#[derive(Debug, Default)]
pub(crate) struct Share {
    files: Vec<Locked>,
    mb: u32,
}

impl Share {
    pub fn mb(&self) -> u32 {
        self.mb
    }
}

/// A file that we have locked. Closing it is not enough to open the lock at once: a program that another
/// thread starts right now has a copy of the file until it runs.
#[derive(Debug)]
struct Locked(File);

impl Locked {
    fn now(file: File) -> Result<Self, TryLockError> {
        file.try_lock().map(|()| Self(file))
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // What stays locked is opened by the system, a little later.
        let _ = self.0.unlock();
    }
}

impl Budget {
    /// The one of this user on this computer.
    pub fn of_this_computer() -> io::Result<Self> {
        let part = system::total_memory() / PART / 1024 / 1024;
        let part = u32::try_from(part).unwrap_or(u32::MAX);
        Ok(Self::new(system::own_folder()?, part.max(LEAST_MB)))
    }

    /// The one of all who use this folder.
    pub fn new(folder: PathBuf, total_mb: u32) -> Self {
        Self {
            folder,
            total_mb,
            stays: OnceLock::new(),
        }
    }

    /// May this process go on when nobody waits for it any more? Its programs hold no share then, so that
    /// others get their answers. That is why only one process at a time may, and this one until its end.
    pub fn may_stay(&self) -> bool {
        let file = || self.open("stays").map_err(TryLockError::Error);
        let stays = self.stays.get_or_init(|| file().and_then(Locked::now));
        !matches!(stays, Err(TryLockError::WouldBlock))
    }

    /// Waits for its turn, and then until there is enough. Whoever calls this holds nothing yet: two that
    /// hold some and wait for more could wait for each other.
    ///
    /// # Errors
    /// `check` says that the question is over.
    pub fn take(
        &self,
        wanted_mb: u32,
        check: impl Fn() -> Result<(), Refusal>,
    ) -> Result<Share, Refusal> {
        let check = || {
            check().map_err(|refusal| match refusal.reason {
                Reason::TimeLimit => Refusal::new(
                    Reason::Busy,
                    format!(
                        "{}, because other questions use the memory",
                        refusal.message
                    ),
                ),
                _ => refusal,
            })
        };
        let wanted_mb = wanted_mb.min(self.total_mb);
        let mut share = Share::default();
        let _gate = self.gate(check)?;
        while self.used(true) + wanted_mb > self.total_mb {
            check()?;
            thread::sleep(PAUSE);
        }
        self.hold(&mut share, wanted_mb);
        Ok(share)
    }

    /// Makes a share so large, without waiting. Nothing changes when there is not enough, or when others
    /// wait for the gate: they come first.
    pub fn enlarge(&self, share: &mut Share, wanted_mb: u32) -> bool {
        let more = wanted_mb.min(self.total_mb).saturating_sub(share.mb);
        if more == 0 {
            return true;
        }
        let Ok(Ok(_gate)) = self.open_gate().map(Locked::now) else {
            return false;
        };
        let enough = self.used(true) + more <= self.total_mb;
        if enough {
            self.hold(share, more);
        }
        enough
    }

    pub fn status(&self) -> MemoryStatus {
        MemoryStatus {
            total_mb: self.total_mb,
            used_mb: self.used(false),
        }
    }

    /// The gate, when it is our turn. A disk that does not let us have it is no reason to refuse a question:
    /// the limits of the program itself hold in any case.
    fn gate(&self, check: impl Fn() -> Result<(), Refusal>) -> Result<Option<Locked>, Refusal> {
        let Ok(gate) = self.open_gate() else {
            return Ok(None);
        };
        match gate.try_lock() {
            Ok(()) => return Ok(Some(Locked(gate))),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(_)) => return Ok(None),
        }
        // The system keeps those who wait in line, but nobody can wait there for a limited time. So a thread
        // does it. When its turn comes too late, it finds nobody and opens the gate again.
        let (tell, told) = mpsc::channel();
        thread::spawn(move || {
            let locked = gate.lock().map(|()| Locked(gate));
            let _ = tell.send(locked);
        });
        loop {
            match told.recv_timeout(PAUSE) {
                Ok(locked) => return Ok(locked.ok()),
                Err(RecvTimeoutError::Timeout) => check()?,
                Err(RecvTimeoutError::Disconnected) => return Ok(None),
            }
        }
    }

    /// How much all shares have together. Only the holder of the gate may `clean`: another process can be
    /// about to lock a file that it has just made.
    fn used(&self, clean: bool) -> u32 {
        let Ok(files) = fs::read_dir(&self.folder) else {
            return 0;
        };
        let mut used = 0;
        for file in files.flatten() {
            let name = file.file_name();
            let size = name.to_str().and_then(|name| name.rsplit_once('-'));
            let Some(mb) = size.and_then(|(_, mb)| mb.parse::<u32>().ok()) else {
                continue;
            };
            let locked = File::open(file.path()).map(|file| Locked::now(file).map(drop));
            match locked {
                Ok(Err(TryLockError::WouldBlock)) => used += mb,
                Ok(_) if clean => drop(fs::remove_file(file.path())),
                _ => {}
            }
        }
        used
    }

    fn hold(&self, share: &mut Share, mb: u32) {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        loop {
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let name = format!("{}-{number}-{mb}", std::process::id());
            let made = File::options()
                .write(true)
                .create_new(true)
                .open(self.folder.join(name));
            match made {
                // Only somebody who asks for the status can have it for a moment.
                Ok(file) if file.lock().is_ok() => {
                    share.files.push(Locked(file));
                    share.mb += mb;
                    return;
                }
                // In a container another process can have our number.
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                _ => return,
            }
        }
    }

    fn open_gate(&self) -> io::Result<File> {
        self.open("gate")
    }

    fn open(&self, name: &str) -> io::Result<File> {
        File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.folder.join(name))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::time::Instant;

    use super::*;
    use crate::testing::Project;

    fn budget(project: &Project, total_mb: u32) -> Budget {
        Budget::new(project.root().path().to_path_buf(), total_mb)
    }

    fn over() -> Result<(), Refusal> {
        Err(Refusal::new(Reason::TimeLimit, "it takes longer than 0 s"))
    }

    fn used(budget: &Budget) -> u32 {
        budget.status().used_mb
    }

    #[test]
    fn a_share_is_given_back() {
        let project = Project::new(&[]);
        let budget = budget(&project, 100);
        let first = budget.take(60, || Ok(())).unwrap();
        let second = budget.take(40, || Ok(())).unwrap();
        assert_eq!((first.mb(), second.mb(), used(&budget)), (60, 40, 100));
        drop(first);
        assert_eq!(used(&budget), 40);
        // Nobody gets more than there is, and then it is alone.
        drop(second);
        let all = budget.take(5000, over).unwrap();
        assert_eq!((all.mb(), used(&budget)), (100, 100));
    }

    #[test]
    fn who_wants_more_than_is_left_waits() {
        let project = Project::new(&[]);
        let budget = budget(&project, 100);
        let first = budget.take(60, || Ok(())).unwrap();
        let refusal = budget.take(60, over).unwrap_err();
        assert_eq!(refusal.reason, Reason::Busy);
        assert_eq!(used(&budget), 60);

        let given = AtomicBool::new(false);
        thread::scope(|threads| {
            let second = threads.spawn(|| {
                let share = budget.take(60, || Ok(())).unwrap();
                assert!(given.load(Ordering::Relaxed));
                share
            });
            // The second one has the gate now, and a third has to stand behind it.
            let begin = Instant::now();
            while Locked::now(budget.open_gate().unwrap()).is_ok() {
                assert!(begin.elapsed() < Duration::from_secs(10));
                thread::sleep(PAUSE);
            }
            assert_eq!(budget.take(1, over).unwrap_err().reason, Reason::Busy);
            let mut small = Share::default();
            assert!(!budget.enlarge(&mut small, 1));
            given.store(true, Ordering::Relaxed);
            drop(first);
            assert_eq!(second.join().unwrap().mb(), 60);
        });
        // The one that gave up at the gate has not kept it.
        assert_eq!(budget.take(100, || Ok(())).unwrap().mb(), 100);
    }

    #[test]
    fn a_share_can_grow_when_there_is_room() {
        let project = Project::new(&[]);
        let budget = budget(&project, 100);
        let mut first = budget.take(20, || Ok(())).unwrap();
        let second = budget.take(50, || Ok(())).unwrap();
        assert!(budget.enlarge(&mut first, 10));
        assert!(budget.enlarge(&mut first, 45));
        assert!(!budget.enlarge(&mut first, 60));
        assert_eq!((first.mb(), used(&budget)), (45, 95));
        drop(second);
        assert!(budget.enlarge(&mut first, 60));
        drop(first);
        assert_eq!(used(&budget), 0);
    }

    #[test]
    fn what_a_dead_process_left_behind_counts_for_nothing() {
        let project = Project::new(&[("1-0-90", ""), ("gate", ""), ("other", "")]);
        let budget = budget(&project, 100);
        assert_eq!(used(&budget), 0);
        assert!(project.root().path().join("1-0-90").exists());
        let share = budget.take(80, over).unwrap();
        assert!(!project.root().path().join("1-0-90").exists());
        assert!(project.root().path().join("other").exists());
        assert_eq!((share.mb(), used(&budget)), (80, 80));
    }

    #[test]
    fn one_process_can_stay() {
        let project = Project::new(&[]);
        let (first, second) = (budget(&project, 100), budget(&project, 100));
        assert!(first.may_stay() && first.may_stay());
        assert!(!second.may_stay());
        drop(first);
        // It has asked once, and that was too early.
        assert!(!second.may_stay());
        assert!(budget(&project, 100).may_stay());
        assert_eq!(used(&second), 0);
    }

    #[test]
    fn a_folder_that_is_gone_stops_nobody() {
        let project = Project::new(&[]);
        let budget = budget(&project, 100);
        fs::remove_dir_all(project.root().path()).unwrap();
        let share = budget.take(80, over).unwrap();
        assert_eq!((share.mb(), used(&budget)), (0, 0));
    }

    #[test]
    fn this_computer_has_some() {
        let budget = Budget::of_this_computer().unwrap();
        assert!(budget.total_mb >= LEAST_MB);
        assert!(budget.folder.is_dir());
    }
}
