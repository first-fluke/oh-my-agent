//! Files on Windows. To open one costs much there, and the first time some milliseconds, because a virus scanner looks at
//! it: what can be known without that.

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::offset_of;
use std::ops::Deref;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{NonNull, null};

use windows_sys::Wdk::Storage::FileSystem::{
    FS_INFORMATION_CLASS, FileFsAttributeInformation, FileFsDeviceInformation,
    NtQueryVolumeInformationFile,
};
use windows_sys::Wdk::System::SystemServices::{FILE_FS_DEVICE_INFORMATION, FILE_REMOTE_DEVICE};
use windows_sys::Win32::Foundation::ERROR_NO_MORE_FILES;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FULL_DIR_INFO, FILE_LIST_DIRECTORY, FileFullDirectoryInfo, GetFileInformationByHandleEx,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READONLY,
    UnmapViewOfFile,
};
use zlib_rs::{Inflate, InflateFlush, Status};

use super::{Kind, State, There};

/// What a folder shows as a file or as a folder lies on the same disk: another one begins behind a kind of link. So one
/// number is enough for all of them.
const DISK: u32 = 0;

/// Between the first day of Windows, 1 January 1601, and that of Git, 1 January 1970, in steps of 100 nanoseconds.
const FIRST_DAY: i64 = 116_444_736_000_000_000;

/// So many of these steps are a second.
const SECOND: i64 = 10_000_000;

/// The number of the disk with this folder, if that is one of this computer with the file system of Windows. Its folders
/// say for each file when somebody has done anything with it, and the times are as exact as those that Git writes down.
pub(crate) fn exact_disk(folder: &Path) -> Option<u32> {
    /// The beginning of what the system says about a file system: the name is as long as it is.
    #[derive(Default)]
    #[repr(C)]
    struct Named {
        attributes: u32,
        longest_name: i32,
        length: u32,
        name: [u16; 16],
    }
    let folder = open(folder)?;
    let device: FILE_FS_DEVICE_INFORMATION = about_disk(&folder, FileFsDeviceInformation)?;
    let named: Named = about_disk(&folder, FileFsAttributeInformation)?;
    let name = named.name.get(..named.length as usize / 2)?;
    let is_ours = device.Characteristics & FILE_REMOTE_DEVICE == 0;
    (is_ours && String::from_utf16_lossy(name) == "NTFS").then_some(DISK)
}

/// What the system says about the disk with a folder that is open.
fn about_disk<T: Default>(folder: &File, what: FS_INFORMATION_CLASS) -> Option<T> {
    let mut about = T::default();
    let mut done = IO_STATUS_BLOCK::default();
    // SAFETY: the folder is open, and the system writes no more than fits. Every caller names the structure that belongs to
    // `what`, or one that begins like it, and for these any bits are a value.
    let status = unsafe {
        NtQueryVolumeInformationFile(
            folder.as_raw_handle(),
            &raw mut done,
            (&raw mut about).cast(),
            size_of::<T>() as u32,
            what,
        )
    };
    (status >= 0).then_some(about)
}

fn open(folder: &Path) -> Option<File> {
    let mut how = OpenOptions::new();
    how.access_mode(FILE_LIST_DIRECTORY);
    how.custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    how.open(folder).ok()
}

/// Nobody knows here how many entries a folder has before it is listed.
pub(crate) fn there(_: &Path) -> Option<There> {
    None
}

/// Room for answers, which begin where a number of 64 bits can begin.
#[repr(C, align(8))]
struct Room([u8; 16 * 1024]);

/// What lies in a folder. To ask for all of this takes no longer than to ask for the names. Nothing when something has a
/// name that is no Unicode, and then somebody else has to list the folder.
pub(crate) fn inside(folder: &Path) -> Option<Vec<(String, There)>> {
    let folder = open(folder)?;
    let mut room = Room([0; _]);
    let mut all = Vec::new();
    loop {
        // SAFETY: the folder is open, and the system writes no more than fits into this place.
        let has_more = unsafe {
            GetFileInformationByHandleEx(
                folder.as_raw_handle(),
                FileFullDirectoryInfo,
                (&raw mut room).cast(),
                size_of_val(&room) as u32,
            )
        };
        if has_more == 0 {
            let why = io::Error::last_os_error().raw_os_error();
            return (why == Some(ERROR_NO_MORE_FILES as i32)).then_some(all);
        }
        let mut rest = room.0.as_slice();
        loop {
            let (next, name, there) = said(rest)?;
            // The folder itself, and the one around it.
            if name != "." && name != ".." {
                all.push((name, there));
            }
            if next == 0 {
                break;
            }
            rest = rest.get(next..)?;
        }
    }
}

/// Reads one entry of a folder: where the next one begins, or 0 for the last, and what it says.
fn said(entry: &[u8]) -> Option<(usize, String, There)> {
    let number = |at: usize| Some(u32::from_ne_bytes(*entry.get(at..)?.first_chunk()?));
    let long = |at: usize| Some(i64::from_ne_bytes(*entry.get(at..)?.first_chunk()?));
    let length = number(offset_of!(FILE_FULL_DIR_INFO, FileNameLength))? as usize;
    let name = entry.get(offset_of!(FILE_FULL_DIR_INFO, FileName)..)?;
    let signs = name.get(..length)?.as_chunks().0.iter();
    let name = if signs
        .clone()
        .all(|&[sign, more]| sign.is_ascii() && more == 0)
    {
        // Nearly every one, and so its text gets the right size at once.
        signs.map(|&[sign, _]| char::from(sign)).collect()
    } else {
        let name = char::decode_utf16(signs.map(|sign| u16::from_ne_bytes(*sign)));
        name.collect::<Result<_, _>>().ok()?
    };
    let attributes = number(offset_of!(FILE_FULL_DIR_INFO, FileAttributes))?;
    // The kind of a link stands here when there is one.
    let link = number(offset_of!(FILE_FULL_DIR_INFO, EaSize))?;
    let is_special = attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    // Others only say that a program looks after the content, for example because it lies elsewhere.
    const STANDS_FOR_ANOTHER: u32 = 0x2000_0000;
    let kind = if is_special && link & STANDS_FOR_ANOTHER != 0 {
        Kind::Other
    } else if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        Kind::Folder
    } else {
        Kind::File
    };
    let created = long(offset_of!(FILE_FULL_DIR_INFO, CreationTime))?;
    let written = long(offset_of!(FILE_FULL_DIR_INFO, LastWriteTime))?;
    let changed = long(offset_of!(FILE_FULL_DIR_INFO, ChangeTime))?;
    let size = long(offset_of!(FILE_FULL_DIR_INFO, EndOfFile))?;
    // Whoever sets the time of a file back changes the file at another time than he writes to it.
    let is_sure = kind == Kind::File && !is_special && written == changed;
    let state = is_sure.then(|| state(created, written, size)).flatten();
    let there = There {
        kind,
        entries: 0,
        disk: DISK,
        state,
    };
    let next = number(offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset))? as usize;
    Some((next, name, there))
}

/// The state as Git for Windows writes it down: there is no number of the file, and when it was made stands in the place of
/// when somebody has done anything with it.
fn state(created: i64, written: i64, size: i64) -> Option<State> {
    let time = |time: i64| {
        let time = u64::try_from(time.checked_sub(FIRST_DAY)?).ok()?;
        let (seconds, rest) = (time / SECOND as u64, time % SECOND as u64);
        Some([seconds as u32, rest as u32 * 100])
    };
    Some(State {
        changed: time(created)?,
        written: time(written)?,
        number: 0,
        size: u32::try_from(size).ok()?,
    })
}

/// A file that is read here and there. The system brings in what somebody looks at.
#[derive(Debug)]
pub(crate) struct Mapped {
    begin: NonNull<u8>,
    size: usize,
}

/// Only for a file that nobody writes to any more, like a pack of Git: that gets its name when it is complete, and
/// then it is only removed. As long as this value is there Git cannot do that, as for a pack that it reads itself, and
/// does it the next time.
pub(crate) fn map(file: &Path) -> Option<Mapped> {
    let file = File::open(file).ok()?;
    let size = usize::try_from(file.metadata().ok()?.len()).ok()?;
    // SAFETY: the file is open, and what is null here may be null: the content has no name for others, and the system
    // decides who may have it.
    let content =
        unsafe { CreateFileMappingW(file.as_raw_handle(), null(), PAGE_READONLY, 0, 0, null()) };
    if content.is_null() {
        return None;
    }
    // SAFETY: the handle is new, open, and nobody else closes it.
    let content = unsafe { OwnedHandle::from_raw_handle(content) };
    // SAFETY: the handle is open. The system looks for a place that is free, and says when there is none.
    let begin = unsafe { MapViewOfFile(content.as_raw_handle(), FILE_MAP_READ, 0, 0, size) };
    let begin = NonNull::new(begin.Value.cast())?;
    Some(Mapped { begin, size })
}

// SAFETY: it is memory that everybody only reads.
unsafe impl Send for Mapped {}
// SAFETY: as above.
unsafe impl Sync for Mapped {}

impl Deref for Mapped {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // SAFETY: so many bytes lie there until this value is dropped, and nobody writes to them.
        unsafe { std::slice::from_raw_parts(self.begin.as_ptr(), self.size) }
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        let begin = MEMORY_MAPPED_VIEW_ADDRESS {
            Value: self.begin.as_ptr().cast(),
        };
        // SAFETY: the place came from the system, and nobody can have a part of it any more.
        unsafe { UnmapViewOfFile(begin) };
    }
}

/// Unpacks a text. This fails when the text has another size than its place.
pub(crate) fn unpack(packed: &[u8], text: &mut [u8]) -> bool {
    /// The largest one that there is.
    const WINDOW: u8 = 15;
    // To make one takes as long as to unpack a small text.
    thread_local!(static STATE: RefCell<Inflate> = RefCell::new(Inflate::new(true, WINDOW)));
    STATE.with_borrow_mut(|state| {
        state.reset(true);
        let done = state.decompress(packed, text, InflateFlush::Finish);
        matches!(done, Ok(Status::StreamEnd)) && state.total_out() == text.len() as u64
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::windows::fs::{FileTimesExt, MetadataExt, symlink_dir, symlink_file};
    use std::process::Command;
    use std::time::Duration;

    use super::*;
    use crate::testing::Project;

    fn at(project: &Project, path: &str) -> There {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let all = inside(&project.root().path().join(folder)).unwrap();
        let found = all.into_iter().find(|(found, _)| found == name);
        found.unwrap().1
    }

    #[test]
    fn what_lies_in_a_folder() {
        let project = Project::new(&[("a/b.ts", ""), ("a/c/d.ts", ""), ("a/.e", "")]);
        let root = project.root().path();
        assert_eq!(exact_disk(root), Some(DISK));
        assert_eq!(exact_disk(&root.join("nothing")), None);
        // A link to a folder that everybody may make, also with Windows as it is delivered.
        let [link, to] = ["link", "c"].map(|name| root.join("a").join(name));
        let mut make = Command::new("cmd");
        make.args(["/c", "mklink", "/J"]).arg(&link).arg(&to);
        assert!(make.output().unwrap().status.success());
        // For these somebody needs more rights.
        let others = symlink_file(root.join("a/b.ts"), root.join("a/file")).is_ok()
            && symlink_dir(&to, root.join("a/folder")).is_ok();
        // As long as a name can be, and more of them than there is room for at once.
        let long = |number: usize| format!("{number:03}{}", "ä".repeat(150));
        for number in 0..200 {
            fs::write(root.join("a").join(long(number)), "").unwrap();
        }
        let mut all = inside(&root.join("a")).unwrap();
        all.sort_by(|(one, _), (other, _)| one.cmp(other));
        let kind = |name: &str| {
            let found = all.iter().find(|(found, _)| found == name);
            found.map(|(_, there)| there.kind)
        };
        assert_eq!(all.len(), 204 + 2 * usize::from(others));
        assert_eq!((all[0].0.as_str(), &all[1].0), (".e", &long(0)));
        assert_eq!(kind("b.ts"), Some(Kind::File));
        assert_eq!(kind("c"), Some(Kind::Folder));
        assert_eq!(kind("link"), Some(Kind::Other));
        if others {
            assert_eq!(kind("file"), Some(Kind::Other));
            assert_eq!(kind("folder"), Some(Kind::Other));
        }
        assert_eq!(inside(&root.join("a/c")).unwrap().len(), 1);
        assert_eq!(inside(&root.join("a/b.ts")), None);
        assert_eq!(inside(&root.join("nothing")), None);
    }

    /// Until what happens next has another time: the clock for files moves in steps, and the longest are of 16 ms.
    fn later() {
        std::thread::sleep(Duration::from_millis(20));
    }

    #[test]
    fn the_state_of_a_file() {
        let project = Project::new(&[("a", "one"), ("b", "two"), ("c/d", "")]);
        let path = |name: &str| project.root().path().join(name);
        let now = path("a").metadata().unwrap();
        // Git takes the numbers from here.
        let time = |time: u64| {
            let time = time - FIRST_DAY as u64;
            let (second, rest) = (time / SECOND as u64, time % SECOND as u64);
            [second as u32, rest as u32 * 100]
        };
        let expected = State {
            changed: time(now.creation_time()),
            written: time(now.last_write_time()),
            number: 0,
            size: 3,
        };
        assert_eq!(at(&project, "a").state, Some(expected));
        assert_eq!(at(&project, "c").state, None);
        // Who puts the time back does something with the file later than he has written to it.
        later();
        let file = File::options().write(true).open(path("a")).unwrap();
        fs::write(path("a"), "two").unwrap();
        file.set_modified(now.modified().unwrap()).unwrap();
        drop(file);
        let after = path("a").metadata().unwrap();
        assert_eq!(after.last_write_time(), now.last_write_time());
        assert_eq!(at(&project, "a").state, None);
        // Also for all the other times.
        let times = fs::FileTimes::new().set_created(now.created().unwrap());
        let file = File::options().write(true).open(path("b")).unwrap();
        file.set_times(times.set_modified(now.modified().unwrap()))
            .unwrap();
        drop(file);
        assert_eq!(at(&project, "b").state, None);
        // Somebody writes to it once more, and all is well again.
        later();
        fs::write(path("b"), "three").unwrap();
        assert_eq!(at(&project, "b").state.unwrap().size, 5);
        // A second name: who writes to the one is not seen at the other, so nothing is sure about both.
        later();
        fs::hard_link(path("b"), path("c/b")).unwrap();
        assert_eq!(at(&project, "b").state, None);
        assert_eq!(at(&project, "c/b").state, None);
    }

    #[test]
    fn a_text_in_its_pack() {
        // `print(zlib.compress(b"aaaaaaaa"))` in Python.
        let packed = b"x\x9cKL\x84\x00\x00\r\xac\x03\t";
        let mut text = [0; 8];
        for _ in 0..2 {
            assert!(unpack(packed, &mut text));
            assert_eq!(&text, b"aaaaaaaa");
            assert!(!unpack(packed, &mut [0; 7]));
            assert!(!unpack(packed, &mut [0; 9]));
            assert!(!unpack(&packed[..5], &mut text));
            assert!(!unpack(b"", &mut text));
            // More can follow, as in a pack.
            assert!(unpack(&[packed, &b"more"[..]].concat(), &mut text));
            // One bit is wrong.
            let mut wrong = *packed;
            wrong[10] ^= 1;
            assert!(!unpack(&wrong, &mut text));
        }
        let project = Project::new(&[("empty", ""), ("a", "text")]);
        let map = |name: &str| map(&project.root().path().join(name));
        assert!(map("empty").is_none() && map("nothing").is_none());
        assert_eq!(&*map("a").unwrap(), b"text");
        // It is closed again.
        fs::remove_file(project.root().path().join("a")).unwrap();
    }
}
