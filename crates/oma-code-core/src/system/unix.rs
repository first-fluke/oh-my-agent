//! macOS and Linux.

use std::fs::{DirBuilder, File};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{DirBuilderExt, FileExt, MetadataExt};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};

/// `/bin/sh` of macOS starts a second shell, which costs twice as much.
const SHELL: &str = if cfg!(target_os = "macos") {
    "/bin/dash"
} else {
    "/bin/sh"
};

/// A program with everything that it starts. All of it ends with this value, and also when our process ends
/// in whatever way.
///
/// This needs somebody who stays behind: a shell that waits at a pipe. Only we have the other end of it.
/// When we are gone the shell ends its process group, and the program was born into this group. As long as
/// nobody has collected the shell, no other process can get its number, so we never end a stranger.
#[derive(Debug)]
pub(crate) struct Group {
    guardian: Child,
    #[cfg(target_os = "linux")]
    members: Mutex<memory::Members>,
}

impl Group {
    pub fn start(command: &mut Command) -> io::Result<(Self, Child)> {
        let mut guardian = Command::new(SHELL);
        guardian
            .args(["-c", "read _; kill -KILL 0"])
            .env_clear()
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let group = Self {
            guardian: spawn(&mut guardian)?,
            #[cfg(target_os = "linux")]
            members: Mutex::default(),
        };
        let child = spawn(command.process_group(group.id()))?;
        Ok((group, child))
    }

    fn id(&self) -> i32 {
        self.guardian.id().cast_signed()
    }

    /// Ends all of it now.
    pub fn end(&self) {
        // SAFETY: it only sends a signal. The group is ours, because the shell is not collected before this
        // value is dropped.
        unsafe { libc::killpg(self.id(), libc::SIGKILL) };
    }
}

/// One start after the other. On macOS a new pipe is open for a moment to every program that starts just then.
/// Such a program would hold the end of somebody else's pipe, and who waits for this end would wait for ever.
pub(crate) fn spawn(command: &mut Command) -> io::Result<Child> {
    static ONE_BY_ONE: Mutex<()> = Mutex::new(());
    let _alone = ONE_BY_ONE.lock().unwrap_or_else(PoisonError::into_inner);
    command.spawn()
}

impl Drop for Group {
    fn drop(&mut self) {
        self.end();
        // It fails only when there is nobody to wait for.
        let _ = self.guardian.wait();
    }
}

/// How much memory a group uses, in bytes, as far as the system tells.
#[cfg(target_os = "macos")]
mod memory {
    use std::ffi::c_int;
    use std::mem;

    impl super::Group {
        /// What Activity Monitor shows: also what is compressed or lies on the disk.
        pub fn memory(&self) -> u64 {
            let mut members = [0 as c_int; 256];
            // SAFETY: the buffer is as long as we say. What the system does not fill stays 0.
            unsafe {
                libc::proc_listpgrppids(
                    self.id(),
                    members.as_mut_ptr().cast(),
                    size_of_val(&members) as c_int,
                )
            };
            members.into_iter().filter(|id| *id != 0).map(of).sum()
        }
    }

    pub fn of(id: c_int) -> u64 {
        // SAFETY: this is plain data, for which zeros are a value.
        let mut usage: libc::rusage_info_v0 = unsafe { mem::zeroed() };
        // SAFETY: the buffer has the form that belongs to this version.
        let failed =
            unsafe { libc::proc_pid_rusage(id, libc::RUSAGE_INFO_V0, (&raw mut usage).cast()) };
        if failed == 0 {
            usage.ri_phys_footprint
        } else {
            0
        }
    }
}

#[cfg(target_os = "linux")]
mod memory {
    use std::fs;
    use std::sync::PoisonError;
    use std::time::{Duration, Instant};

    /// To find the members of a group is to read about every process there is. So it is not done at each look.
    const AGAIN: Duration = Duration::from_millis(500);

    /// Who was in the group when somebody last looked.
    #[derive(Debug, Default)]
    pub struct Members {
        seen: Option<Instant>,
        ids: Vec<u32>,
    }

    impl super::Group {
        /// What belongs to it alone: not the pages of files that others can use as well.
        pub fn memory(&self) -> u64 {
            let ours = |id: &u32| group_of(*id) == Some(self.id());
            let mut members = self.members.lock().unwrap_or_else(PoisonError::into_inner);
            if members.seen.is_none_or(|seen| seen.elapsed() > AGAIN) {
                members.ids = processes().into_iter().filter(ours).collect();
                members.seen = Some(Instant::now());
            }
            let ids = members.ids.iter().copied();
            ids.filter(ours).map(of).sum()
        }
    }

    fn processes() -> Vec<u32> {
        let Ok(processes) = fs::read_dir("/proc") else {
            return Vec::new();
        };
        let names = processes.flatten().map(|process| process.file_name());
        names
            .filter_map(|name| name.to_str()?.parse().ok())
            .collect()
    }

    fn group_of(id: u32) -> Option<i32> {
        let stat = fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
        // The name of the program stands in brackets and can have any character: state, parent and group come
        // behind the last bracket.
        let (_, rest) = stat.rsplit_once(')')?;
        rest.split_whitespace().nth(2)?.parse().ok()
    }

    pub fn of(id: u32) -> u64 {
        let status = fs::read_to_string(format!("/proc/{id}/status")).unwrap_or_default();
        let field = |name: &str| {
            let line = status.lines().find_map(|line| line.strip_prefix(name))?;
            line.split_whitespace().next()?.parse::<u64>().ok()
        };
        // Some sandboxes only know the whole.
        let anonymous = field("RssAnon:").or_else(|| field("VmRSS:"));
        let parts = [anonymous, field("RssShmem:"), field("VmSwap:")];
        parts.into_iter().flatten().sum::<u64>() * 1024
    }
}

/// How much memory this process uses, in bytes.
pub(crate) fn own_memory() -> u64 {
    #[cfg(target_os = "macos")]
    let id = std::process::id().cast_signed();
    #[cfg(target_os = "linux")]
    let id = std::process::id();
    memory::of(id)
}

/// Is our output a pipe that nobody reads any more?
pub(crate) fn nobody_reads() -> bool {
    let mut output = libc::pollfd {
        fd: libc::STDOUT_FILENO,
        // Without this macOS says nothing about the other end.
        events: libc::POLLOUT,
        revents: 0,
    };
    // SAFETY: the pointer leads to one entry, as we say. The last argument is the time to wait.
    let found = unsafe { libc::poll(&raw mut output, 1, 0) };
    found == 1 && output.revents & (libc::POLLHUP | libc::POLLERR) != 0
}

/// The same file for another thread, also when another one has its name by now.
pub(crate) fn reopen(file: &File) -> io::Result<File> {
    file.try_clone()
}

/// Fills `room` with what a file has from this place on.
pub(crate) fn read_at(file: &File, at: u64, room: &mut [u8]) -> io::Result<()> {
    file.read_exact_at(room, at)
}

/// The memory of the computer in bytes, or of the container when that has less.
pub(crate) fn total_memory() -> u64 {
    // SAFETY: both only return a number.
    let (pages, size) = unsafe {
        (
            libc::sysconf(libc::_SC_PHYS_PAGES),
            libc::sysconf(libc::_SC_PAGESIZE),
        )
    };
    let all = u64::try_from(pages).unwrap_or(0) * u64::try_from(size).unwrap_or(0);
    if cfg!(target_os = "linux")
        && let Ok(limit) = std::fs::read_to_string("/sys/fs/cgroup/memory.max")
        && let Ok(limit) = limit.trim().parse::<u64>()
    {
        return all.min(limit);
    }
    all
}

/// A folder that belongs to this user alone, made when it is missing. It lies with the temporary files, and what
/// stands in it is there for all questions, whichever process asks them.
///
/// # Errors
/// It cannot be made, or somebody else has it.
pub fn own_folder() -> io::Result<PathBuf> {
    // SAFETY: it only returns a number.
    let user = unsafe { libc::geteuid() };
    let folder = std::env::temp_dir().join(format!("oma-code-{user}"));
    match DirBuilder::new().mode(0o700).create(&folder) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    // The temporary folder can be the same for all users, and one of them can have been there before us.
    let found = folder.symlink_metadata()?;
    if found.is_dir() && found.uid() == user {
        Ok(folder)
    } else {
        Err(io::Error::from(ErrorKind::PermissionDenied))
    }
}
