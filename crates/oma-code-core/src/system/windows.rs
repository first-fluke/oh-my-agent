//! Windows.

use std::fs;
use std::io::{self, ErrorKind};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::ptr;

use windows_sys::Wdk::Storage::FileSystem::{
    FILE_PIPE_CLOSING_STATE, FILE_PIPE_DISCONNECTED_STATE, FILE_PIPE_LOCAL_INFORMATION,
    FilePipeLocalInformation, NtQueryInformationFile,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
    TerminateJobObject,
};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, GetCurrentProcess};

/// A program with everything that it starts. All of it ends with this value, and also when our process ends
/// in whatever way: the system ends what is in a job when nobody has the job open any more, and only we
/// have.
#[derive(Debug)]
pub(crate) struct Group {
    job: OwnedHandle,
}

impl Group {
    pub fn start(command: &mut Command) -> io::Result<(Self, Child)> {
        // SAFETY: both pointers may be null: nobody else can open this job, and no program inherits it.
        let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the handle is new, open, and nobody else closes it.
        let job = unsafe { OwnedHandle::from_raw_handle(job) };
        let group = Self { job };
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        // The system counts the memory of a job only when it has a limit. Ours is the watch, which can say
        // why it ended a program, so this one is out of reach.
        limits.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_JOB_MEMORY;
        limits.JobMemoryLimit = usize::MAX / 2;
        // SAFETY: the pointer leads to the structure that belongs to this kind of information.
        let set = unsafe {
            SetInformationJobObject(
                group.job.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut child = spawn(command)?;
        // What the program starts before the next step would not belong to the job. Ours start nothing that
        // early.
        // SAFETY: both handles are open.
        let assigned =
            unsafe { AssignProcessToJobObject(group.job.as_raw_handle(), child.as_raw_handle()) };
        if assigned == 0 {
            let error = io::Error::last_os_error();
            // It is over already, or it does not run without us knowing how to end it.
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        Ok((group, child))
    }

    /// Ends all of it now.
    pub fn end(&self) {
        // SAFETY: the handle is open.
        unsafe { TerminateJobObject(self.job.as_raw_handle(), 1) };
    }

    /// How much memory all of it had at most so far, in bytes.
    pub fn memory(&self) -> u64 {
        let mut found = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        // SAFETY: the pointer leads to the structure that belongs to this kind of information.
        let told = unsafe {
            QueryInformationJobObject(
                self.job.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&raw mut found).cast(),
                size_of_val(&found) as u32,
                ptr::null_mut(),
            )
        };
        if told == 0 {
            0
        } else {
            found.PeakJobMemoryUsed as u64
        }
    }
}

/// Without a window. A host that has none itself would get one for each program.
pub(crate) fn spawn(command: &mut Command) -> io::Result<Child> {
    command.creation_flags(CREATE_NO_WINDOW).spawn()
}

/// How much memory this process uses, in bytes.
pub(crate) fn own_memory() -> u64 {
    let mut found = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&found) as u32;
    // SAFETY: the pointer leads to one of the structures that belong here, and `size` says which.
    let told =
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut found).cast(), size) };
    if told == 0 {
        0
    } else {
        found.PrivateUsage as u64
    }
}

/// Is our output a pipe that nobody reads any more?
pub(crate) fn nobody_reads() -> bool {
    let mut found = FILE_PIPE_LOCAL_INFORMATION::default();
    let mut done = IO_STATUS_BLOCK::default();
    // SAFETY: the pointer leads to the structure that belongs to this kind of information. For what is no
    // pipe the system has none and says so.
    let status = unsafe {
        NtQueryInformationFile(
            io::stdout().as_raw_handle(),
            &raw mut done,
            (&raw mut found).cast(),
            size_of_val(&found) as u32,
            FilePipeLocalInformation,
        )
    };
    let gone = [FILE_PIPE_CLOSING_STATE, FILE_PIPE_DISCONNECTED_STATE];
    status >= 0 && gone.contains(&found.NamedPipeState)
}

/// The memory of the computer in bytes.
pub(crate) fn total_memory() -> u64 {
    let mut found = MEMORYSTATUSEX::default();
    found.dwLength = size_of_val(&found) as u32;
    // SAFETY: the structure says its own size.
    let told = unsafe { GlobalMemoryStatusEx(&mut found) };
    if told == 0 { 0 } else { found.ullTotalPhys }
}

/// A folder that belongs to this user alone, made when it is missing. It lies with the temporary files, and what
/// stands in it is there for all questions, whichever process asks them.
///
/// # Errors
/// It cannot be made, or somebody else has it.
pub fn own_folder() -> io::Result<PathBuf> {
    // The temporary folder is the user's own here.
    let folder = std::env::temp_dir().join("oma-code");
    match fs::create_dir(&folder) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => Err(error),
        _ => Ok(folder),
    }
}
