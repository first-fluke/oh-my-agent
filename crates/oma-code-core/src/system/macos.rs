//! What only macOS says in one step: how many entries a folder has.

use std::ffi::{CStr, CString};
use std::mem;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::Kind;

/// Does the disk under this folder know how many entries a folder has? Another one can lie at the end of a network, where
/// every question takes its time.
pub(crate) fn counts_entries(folder: &Path) -> bool {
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
        assert!(counts_entries(root));
        assert!(!counts_entries(Path::new("/dev")));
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
}
