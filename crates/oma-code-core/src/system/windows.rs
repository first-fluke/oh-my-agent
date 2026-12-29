//! Windows.

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::windows::fs::FileExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::ptr;

use windows_sys::Wdk::Storage::FileSystem::{
    FILE_PIPE_CLOSING_STATE, FILE_PIPE_DISCONNECTED_STATE, FILE_PIPE_LOCAL_INFORMATION,
    FilePipeLocalInformation, NtQueryInformationFile,
};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_GENERIC_READ, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, ReOpenFile,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
    TerminateJobObject,
};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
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
    let mut found = PROCESS_MEMORY_COUNTERS_EX2::default();
    let mut ask = |size: usize| {
        // SAFETY: the pointer leads to the larger one of the structures that belong here. The smaller one is its beginning,
        // and `size` says which is meant.
        let told = unsafe {
            K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut found).cast(), size as u32)
        };
        told != 0
    };
    // Windows before the autumn of 2023 only knows the smaller one.
    if !ask(size_of::<PROCESS_MEMORY_COUNTERS_EX2>())
        && !ask(size_of::<PROCESS_MEMORY_COUNTERS_EX>())
    {
        return 0;
    }
    // Pages of files belong to the working set as well, above all those of Git's packs. They are no memory that we need:
    // Windows takes them for others without a word, as macOS does. Where it does not say how many pages are private, zero
    // stands there, and all of them count.
    let of_files = match found.PrivateWorkingSetSize {
        0 => 0,
        private => found.WorkingSetSize.saturating_sub(private),
    };
    // Private usage counts committed pages before we touch them. The peak working set
    // limits that charge even when Windows later pages memory out. Private usage falls
    // again when we release the allocation.
    let touched = found.PeakWorkingSetSize.saturating_sub(of_files);
    found.PrivateUsage.min(touched) as u64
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

/// The same file for another thread, also when another one has its name by now. Threads that read with the same handle wait
/// for each other.
pub(crate) fn reopen(file: &File) -> io::Result<File> {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    // SAFETY: the file is open for as long as we have it here.
    let file = unsafe { ReOpenFile(file.as_raw_handle(), FILE_GENERIC_READ, share, 0) };
    if file == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: nobody else has this handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(file) }.into())
}

/// Fills `room` with what a file has from this place on.
pub(crate) fn read_at(file: &File, mut at: u64, mut room: &mut [u8]) -> io::Result<()> {
    while !room.is_empty() {
        let count = file.seek_read(room, at)?;
        if count == 0 {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        at += count as u64;
        room = &mut room[count..];
    }
    Ok(())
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

#[test]
fn memory_committed_touched_and_released() {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree,
    };

    // A peak belongs to the lifetime of a process. Give this test a process of its own.
    if crate::testing::work().is_none() {
        let test = "system::windows::memory_committed_touched_and_released";
        let result = crate::testing::helper(test, "memory").output().unwrap();
        let report = String::from_utf8_lossy(&result.stdout);
        let errors = String::from_utf8_lossy(&result.stderr);
        assert!(
            result.status.success() && report.contains("1 passed"),
            "{report}{errors}"
        );
        return;
    }

    const MIB: usize = 1024 * 1024;
    const SIZE: usize = 300 * MIB;
    let project = crate::testing::Project::new(&[("file", &"a".repeat(8 * MIB))]);
    let before = own_memory();
    // SAFETY: Windows chooses the address of a new private block.
    let block =
        unsafe { VirtualAlloc(ptr::null(), SIZE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!block.is_null());
    let committed = own_memory();
    // Each page counts once for each place at which it lies, so the file need not be large.
    let file = project.root().path().join("file");
    let files: Vec<_> = (0..10).map(|_| super::map(&file).unwrap()).collect();
    let pages = files.iter().flat_map(|file| file.iter().step_by(4096));
    assert_eq!(pages.filter(|byte| **byte == b'a').count(), 80 * MIB / 4096);
    let with_files = own_memory();
    // SAFETY: the whole block is writable and belongs to this test until VirtualFree.
    unsafe { ptr::write_bytes(block.cast::<u8>(), 1, SIZE) };
    let touched = own_memory();
    // SAFETY: the base address and a size of zero release the whole allocation.
    assert_ne!(unsafe { VirtualFree(block, 0, MEM_RELEASE) }, 0);
    let released = own_memory();
    drop(files);
    // Allow for the test runner and the pages of the program itself.
    let small = before + 32 * MIB as u64;
    assert!(committed < small, "{committed} after committing");
    assert!(with_files < small, "{with_files} after reading files");
    assert!(touched >= SIZE as u64, "{touched} after writing");
    assert!(released < small, "{released} after releasing");
}
