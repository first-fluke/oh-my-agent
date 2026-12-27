//! Files on macOS, where nothing costs as much as to open one: what can be known without that.

use std::ffi::{CStr, CString, c_int, c_ulong};
use std::fs::File;
use std::ops::Deref;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::ptr::{NonNull, null_mut};
use std::{io, mem};

use super::{Kind, State, There};

/// The number of the disk with this folder, if that is one of a Mac. Such a disk knows how many entries a folder has, and
/// its times are exact. Another one can lie at the end of a network, where every question takes its time.
///
/// After a restart the number can be another one.
pub(crate) fn exact_disk(folder: &Path) -> Option<u32> {
    let number = folder.metadata().ok()?.dev();
    let folder = CString::new(folder.as_os_str().as_bytes()).ok()?;
    // SAFETY: this is plain data, for which zeros are a value.
    let mut disk: libc::statfs = unsafe { mem::zeroed() };
    // SAFETY: the path ends with a zero, and the system writes one structure of this form.
    let failed = unsafe { libc::statfs(folder.as_ptr(), &raw mut disk) };
    // SAFETY: a name of the system ends with a zero, and zeros stood there before.
    let is_apfs = failed == 0 && unsafe { CStr::from_ptr(disk.f_fstypename.as_ptr()) } == c"apfs";
    is_apfs.then_some(number as u32)
}

/// Makes a copy of a file that takes room only for what somebody changes in one of the two. That works on one disk of a
/// Mac.
///
/// # Errors
/// There is something already, or the two do not lie on such a disk.
pub fn clone_file(from: &Path, to: &Path) -> io::Result<()> {
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both paths end with a zero, and the system only reads them.
    match unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 0) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

/// What is asked about something. The system answers with the length of the answer, which of these it has, and then one
/// after the other, always in this order. A name lies behind them, and here stands only where.
const ASKED: libc::attrlist = libc::attrlist {
    bitmapcount: libc::ATTR_BIT_MAP_COUNT,
    reserved: 0,
    commonattr: libc::ATTR_CMN_RETURNED_ATTRS
        | libc::ATTR_CMN_NAME
        | libc::ATTR_CMN_DEVID
        | libc::ATTR_CMN_OBJTYPE
        | libc::ATTR_CMN_MODTIME
        | libc::ATTR_CMN_CHGTIME
        | libc::ATTR_CMN_FILEID,
    volattr: 0,
    dirattr: libc::ATTR_DIR_ENTRYCOUNT,
    fileattr: libc::ATTR_FILE_DATALENGTH,
    forkattr: 0,
};
const NAME: usize = 24;
const DISK: usize = NAME + 8;
const KIND: usize = DISK + 4;
const WRITTEN: usize = KIND + 4;
const CHANGED: usize = WRITTEN + 16;
const NUMBER: usize = CHANGED + 16;
/// How many entries a folder has, or how large a file is.
const SIZE: usize = NUMBER + 8;

const FILE: u32 = 1;
const FOLDER: u32 = 2;

/// Room for answers, which begin where a number of 64 bits can begin.
#[repr(C, align(8))]
struct Room<const N: usize>([u8; N]);

/// Reads an answer. Nothing when it lacks something, which other disks than those of a Mac can have.
fn said(answer: &[u8]) -> Option<(&[u8], There)> {
    let number = |at: usize| Some(u32::from_ne_bytes(*answer.get(at..)?.first_chunk()?));
    if number(4)? != ASKED.commonattr {
        return None;
    }
    let begin = NAME.checked_add(usize::try_from(number(NAME)?).ok()?)?;
    let name = answer.get(begin..)?;
    let name = &name[..name.iter().position(|byte| *byte == 0)?];
    let mut there = There {
        kind: Kind::Other,
        entries: 0,
        disk: number(DISK)?,
        state: None,
    };
    match number(KIND)? {
        FILE if number(16)? == ASKED.fileattr => {
            there.kind = Kind::File;
            there.state = Some(State {
                changed: [number(CHANGED)?, number(CHANGED + 8)?],
                written: [number(WRITTEN)?, number(WRITTEN + 8)?],
                number: number(NUMBER)?,
                size: number(SIZE)?,
            });
        }
        FOLDER if number(12)? == ASKED.dirattr => {
            there.kind = Kind::Folder;
            there.entries = number(SIZE)?;
        }
        FILE | FOLDER => return None,
        _ => {}
    }
    Some((name, there))
}

/// What lies at a path, without opening it and without following a link. Nothing when its name has another spelling on the
/// disk.
pub(crate) fn there(path: &Path) -> Option<There> {
    let name = path.file_name()?.as_bytes();
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut asked = ASKED;
    let mut room = Room([0; 1024]);
    // SAFETY: the path ends with a zero, and both structures are plain data as long as we say.
    let failed = unsafe {
        libc::getattrlist(
            path.as_ptr(),
            (&raw mut asked).cast(),
            (&raw mut room).cast(),
            size_of_val(&room),
            libc::FSOPT_NOFOLLOW,
        )
    };
    let (known, there) = said(&room.0).filter(|_| failed == 0)?;
    (known == name).then_some(there)
}

/// What lies in a folder. To ask for all of this takes no longer than to ask for the names. Nothing when the disk does not
/// know it, and then somebody else has to list the folder.
pub(crate) fn inside(folder: &Path) -> Option<Vec<(String, There)>> {
    let folder = File::open(folder).ok()?;
    let mut asked = ASKED;
    let mut room = Room([0; 16 * 1024]);
    let mut all = Vec::new();
    loop {
        // SAFETY: the folder is open, and both structures are plain data as long as we say.
        let count = unsafe {
            libc::getattrlistbulk(
                folder.as_raw_fd(),
                (&raw mut asked).cast(),
                (&raw mut room).cast(),
                size_of_val(&room),
                0,
            )
        };
        if count <= 0 {
            return (count == 0).then_some(all);
        }
        let mut rest = room.0.as_slice();
        for _ in 0..count {
            let length = u32::from_ne_bytes(*rest.first_chunk()?);
            let answer = rest.split_off(..usize::try_from(length).ok()?)?;
            let (name, there) = said(answer)?;
            all.push((String::from_utf8(name.to_vec()).ok()?, there));
        }
    }
}

/// A file that is read here and there. The system brings in what somebody looks at.
#[derive(Debug)]
pub(crate) struct Mapped {
    begin: NonNull<u8>,
    size: usize,
}

/// Only for a file that nobody writes to any more, like a pack of Git: that gets its name when it is complete, and
/// then it is only removed. Even so it stays here as long as this value.
pub(crate) fn map(file: &Path) -> Option<Mapped> {
    let file = File::open(file).ok()?;
    let size = usize::try_from(file.metadata().ok()?.len()).ok()?;
    // SAFETY: the system looks for a place that is free, and says when there is none.
    let begin = unsafe {
        libc::mmap(
            null_mut(),
            size,
            libc::PROT_READ,
            libc::MAP_PRIVATE,
            file.as_raw_fd(),
            0,
        )
    };
    let begin = NonNull::new(begin.cast()).filter(|_| begin != libc::MAP_FAILED)?;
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
        // SAFETY: the place came from the system with this size, and nobody can have a part of it any more.
        unsafe { libc::munmap(self.begin.as_ptr().cast(), self.size) };
    }
}

/// Unpacks a text with zlib, which is a part of the system. This fails when the text has another size than its place.
pub(crate) fn unpack(packed: &[u8], text: &mut [u8]) -> bool {
    #[link(name = "z")]
    unsafe extern "C" {
        fn uncompress2(
            text: *mut u8,
            size: *mut c_ulong,
            packed: *const u8,
            packed_size: *mut c_ulong,
        ) -> c_int;
    }
    let (mut size, mut packed_size) = (text.len() as c_ulong, packed.len() as c_ulong);
    // SAFETY: both places have the size that we say, and zlib stays inside of them whatever is packed there.
    let failed = unsafe {
        uncompress2(
            text.as_mut_ptr(),
            &raw mut size,
            packed.as_ptr(),
            &raw mut packed_size,
        )
    };
    failed == 0 && size == text.len() as c_ulong
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::testing::Project;

    #[test]
    fn a_copy_that_costs_nothing() {
        let project = Project::new(&[("a", "one")]);
        let [a, b] = ["a", "b"].map(|name| project.root().path().join(name));
        clone_file(&a, &b).unwrap();
        fs::write(&a, "two").unwrap();
        assert_eq!(fs::read_to_string(&b).unwrap(), "one");
        // What is there already stays.
        assert!(clone_file(&a, &b).is_err());
        assert!(clone_file(&a, Path::new("/dev/b")).is_err());
        assert_eq!(fs::read_to_string(&b).unwrap(), "one");
    }

    #[test]
    fn what_lies_at_a_path() {
        let project = Project::new(&[("a/b.ts", ""), ("a/c/d.ts", ""), ("a/.e", "")]);
        let root = project.root().path();
        symlink(root.join("a/b.ts"), root.join("a/link")).unwrap();
        assert_eq!(exact_disk(root), Some(there(&root.join("a")).unwrap().disk));
        assert_eq!(exact_disk(Path::new("/dev")), None);
        let about = |there: There| (there.kind, there.entries);
        for (path, expected) in [
            ("a", Some((Kind::Folder, 4))),
            ("a/c", Some((Kind::Folder, 1))),
            ("a/b.ts", Some((Kind::File, 0))),
            ("a/B.ts", None),
            ("a/link", Some((Kind::Other, 0))),
            ("nothing", None),
        ] {
            assert_eq!(there(&root.join(path)).map(about), expected, "{path}");
        }
        // As long as a name can be, and more of them than there is room for at once.
        let long = |number: usize| format!("{number:03}{}", "ä".repeat(126));
        for number in 0..200 {
            std::fs::write(root.join("a").join(long(number)), "").unwrap();
        }
        let mut all = inside(&root.join("a")).unwrap();
        all.sort_by(|(one, _), (other, _)| one.cmp(other));
        assert_eq!(all.len(), 204);
        assert_eq!((all[0].0.as_str(), &all[1].0), (".e", &long(0)));
        for (name, about) in all {
            assert_eq!(there(&root.join("a").join(&name)), Some(about), "{name}");
        }
        assert_eq!(inside(&root.join("a/c")).unwrap().len(), 1);
        assert_eq!(inside(&root.join("a/b.ts")), None);
        assert_eq!(inside(&root.join("nothing")), None);
    }

    #[test]
    fn the_state_of_a_file() {
        let project = Project::new(&[("a", "one"), ("b", "one")]);
        let path = |name: &str| project.root().path().join(name);
        let state = |name: &str| {
            let there = there(&path(name)).unwrap();
            let now = path(name).symlink_metadata().unwrap();
            // Git takes the numbers from here.
            let times = [now.ctime(), now.ctime_nsec(), now.mtime(), now.mtime_nsec()];
            let [changed, changed_nanos, written, written_nanos] = times.map(|time| time as u32);
            let expected = State {
                changed: [changed, changed_nanos],
                written: [written, written_nanos],
                number: now.ino() as u32,
                size: now.size() as u32,
            };
            let state = there.state.unwrap();
            assert_eq!((state, there.disk), (expected, now.dev() as u32));
            state
        };
        let before = state("a");
        assert_eq!(state("a"), before);
        assert_eq!(before.size, 3);
        // Who puts the time back is seen by the other one.
        let time = path("a").metadata().unwrap().modified().unwrap();
        project.write("a", "two");
        let file = File::options().write(true).open(path("a")).unwrap();
        file.set_modified(time).unwrap();
        let after = state("a");
        assert_eq!(
            (after.written, after.number),
            (before.written, before.number)
        );
        assert!(after.changed > before.changed);
        // Another file is another one, whatever its times say.
        std::fs::rename(path("b"), path("a")).unwrap();
        assert_ne!(state("a").number, before.number);
    }

    #[test]
    fn a_text_in_its_pack() {
        // `print(zlib.compress(b"aaaaaaaa"))` in Python.
        let packed = b"x\x9cKL\x84\x00\x00\r\xac\x03\t";
        let mut text = [0; 8];
        assert!(unpack(packed, &mut text));
        assert_eq!(&text, b"aaaaaaaa");
        assert!(!unpack(packed, &mut [0; 7]));
        assert!(!unpack(packed, &mut [0; 9]));
        assert!(!unpack(&packed[..5], &mut text));
        assert!(!unpack(b"", &mut text));
        let project = Project::new(&[("empty", ""), ("a", "text")]);
        let map = |name: &str| map(&project.root().path().join(name));
        assert!(map("empty").is_none() && map("nothing").is_none());
        let text = map("a").unwrap();
        std::fs::remove_file(project.root().path().join("a")).unwrap();
        assert_eq!(&*text, b"text");
    }
}
