//! Files on macOS, where nothing costs as much as to open one: what can be known without that.

use std::ffi::{CStr, CString, c_int, c_ulong};
use std::fs::File;
use std::mem;
use std::ops::Deref;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::ptr::{NonNull, null_mut};

use super::{Kind, State};

/// Is this the disk of a Mac? It knows how many entries a folder has, and its times are exact. Another one can lie at the
/// end of a network, where every question takes its time.
pub(crate) fn is_apfs(folder: &Path) -> bool {
    let Ok(folder) = CString::new(folder.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: this is plain data, for which zeros are a value.
    let mut disk: libc::statfs = unsafe { mem::zeroed() };
    // SAFETY: the path ends with a zero, and the system writes one structure of this form.
    let failed = unsafe { libc::statfs(folder.as_ptr(), &raw mut disk) };
    // SAFETY: a name of the system ends with a zero, and zeros stood there before.
    failed == 0 && unsafe { CStr::from_ptr(disk.f_fstypename.as_ptr()) } == c"apfs"
}

/// What lies at a path, and how many entries that has, without opening it and without following a link. Nothing when it is
/// neither a file nor a folder, and when its name has another spelling on the disk.
pub(crate) fn there(path: &Path) -> Option<(Kind, u32)> {
    /// The length of the answer, which attributes it has, and these one after the other. The name lies behind them.
    #[repr(C, align(4))]
    struct Said([u8; 1024]);
    const NAME: usize = 24;
    const KIND: usize = NAME + 8;
    const ENTRIES: usize = KIND + 4;
    const FILE: u32 = 1;
    const FOLDER: u32 = 2;

    let name = path.file_name()?.as_bytes();
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut asked = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS | libc::ATTR_CMN_NAME | libc::ATTR_CMN_OBJTYPE,
        volattr: 0,
        dirattr: libc::ATTR_DIR_ENTRYCOUNT,
        fileattr: 0,
        forkattr: 0,
    };
    let mut said = Said([0; 1024]);
    // SAFETY: the path ends with a zero, and both structures are plain data as long as we say.
    let failed = unsafe {
        libc::getattrlist(
            path.as_ptr(),
            (&raw mut asked).cast(),
            (&raw mut said).cast(),
            size_of::<Said>(),
            libc::FSOPT_NOFOLLOW,
        )
    };
    let number = |at: usize| Some(u32::from_ne_bytes(*said.0.get(at..)?.first_chunk()?));
    let has = [number(4)?, number(12)?];
    if failed != 0 || has[0] != asked.commonattr {
        return None;
    }
    let begin = NAME.checked_add(usize::try_from(number(NAME)?).ok()?)?;
    if said.0.get(begin..)?.strip_prefix(name)?.first() != Some(&0) {
        return None;
    }
    match number(KIND)? {
        FILE => Some((Kind::File, 0)),
        FOLDER if has[1] == asked.dirattr => Some((Kind::Folder, number(ENTRIES)?)),
        _ => None,
    }
}

/// The number of the disk on which something lies. After a restart it can be another one.
pub(crate) fn disk(path: &Path) -> Option<u64> {
    path.metadata().ok().map(|now| now.dev())
}

/// The state of a file on this disk, or nothing when something else lies there.
pub(crate) fn state(file: &Path, disk: u64) -> Option<State> {
    let now = file.symlink_metadata().ok()?;
    if !now.is_file() || now.dev() != disk {
        return None;
    }
    let times = [now.ctime(), now.ctime_nsec(), now.mtime(), now.mtime_nsec()];
    let [changed, changed_nanos, written, written_nanos] = times.map(|time| time as u32);
    Some(State {
        changed: [changed, changed_nanos],
        written: [written, written_nanos],
        number: now.ino() as u32,
        size: now.size() as u32,
    })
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
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::testing::Project;

    #[test]
    fn what_lies_at_a_path() {
        let project = Project::new(&[("a/b.ts", ""), ("a/c/d.ts", ""), ("a/.e", "")]);
        let root = project.root().path();
        symlink(root.join("a/b.ts"), root.join("link")).unwrap();
        assert!(is_apfs(root));
        assert!(!is_apfs(Path::new("/dev")));
        for (path, expected) in [
            ("a", Some((Kind::Folder, 3))),
            ("a/c", Some((Kind::Folder, 1))),
            ("a/b.ts", Some((Kind::File, 0))),
            ("a/B.ts", None),
            ("link", None),
            ("nothing", None),
        ] {
            assert_eq!(there(&root.join(path)), expected, "{path}");
        }
        assert_eq!(there(Path::new("/dev/null")), None);
        // As long as a name can be.
        let long = "ä".repeat(127) + "a";
        std::fs::write(root.join(&long), "").unwrap();
        assert_eq!(there(&root.join(&long)), Some((Kind::File, 0)));
    }

    #[test]
    fn the_state_of_a_file() {
        let project = Project::new(&[("a", "one"), ("b", "one")]);
        let path = |name: &str| project.root().path().join(name);
        let disk = disk(project.root().path()).unwrap();
        let state = |name: &str| state(&path(name), disk);
        symlink("a", path("link")).unwrap();
        for nothing in ["", "c", "link"] {
            assert_eq!(state(nothing), None, "{nothing}");
        }
        assert_eq!(super::state(&path("a"), disk + 1), None);
        let before = state("a").unwrap();
        assert_eq!(state("a"), Some(before));
        assert_eq!(before.size, 3);
        // Who puts the time back is seen by the other one.
        let time = path("a").metadata().unwrap().modified().unwrap();
        project.write("a", "two");
        let file = File::options().write(true).open(path("a")).unwrap();
        file.set_modified(time).unwrap();
        let after = state("a").unwrap();
        assert_eq!(
            (after.written, after.number),
            (before.written, before.number)
        );
        assert!(after.changed > before.changed);
        // Another file is another one, whatever its times say.
        std::fs::rename(path("b"), path("a")).unwrap();
        assert_ne!(state("a").unwrap().number, before.number);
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
