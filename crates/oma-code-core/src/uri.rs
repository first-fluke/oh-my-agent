//! Addresses of files, as language servers write them.

use std::path::{Path, PathBuf};

use crate::root::without_prefix;

/// `file:///folder/a%20b.py`. `C:\folder` on Windows is `file:///C:/folder`.
pub fn from_path(file: &Path) -> String {
    let bytes = if cfg!(windows) {
        let path = file.to_string_lossy();
        let path = without_prefix(&path).unwrap_or_else(|| path.into_owned());
        path.replace('\\', "/").into_bytes()
    } else {
        file.as_os_str().as_encoded_bytes().to_vec()
    };
    let mut uri = String::from(match bytes.as_slice() {
        // The folder of another computer has its name there.
        [b'/', b'/', ..] if cfg!(windows) => "file:",
        [b'/', ..] => "file://",
        _ => "file:///",
    });
    for byte in bytes {
        let plain = byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte);
        if plain || (cfg!(windows) && byte == b':') {
            uri.push(byte.into());
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

/// The file that an address means. Nothing for the address of something else.
pub fn to_path(uri: &str) -> Option<PathBuf> {
    let path = decoded(uri.strip_prefix("file://")?)?;
    if !cfg!(windows) {
        return path.starts_with('/').then(|| path.into());
    }
    let path = path.replace('/', "\\");
    Some(match path.strip_prefix('\\') {
        // The drive has a large letter, as in the paths of the system.
        Some(local) if local.as_bytes().get(1) == Some(&b':') => {
            PathBuf::from(local[..1].to_uppercase() + &local[1..])
        }
        Some(_) => path.into(),
        None => format!("\\\\{path}").into(),
    })
}

/// Nothing when it is no text in the end.
fn decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((byte, behind)) = rest.split_first() {
        let digits = behind.get(..2).filter(|_| *byte == b'%');
        let digits = digits.and_then(|digits| str::from_utf8(digits).ok());
        if let Some(coded) = digits.and_then(|digits| u8::from_str_radix(digits, 16).ok()) {
            bytes.push(coded);
            rest = &behind[2..];
        } else {
            bytes.push(*byte);
            rest = behind;
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_leads_back_to_its_file() {
        let folder = std::env::temp_dir();
        for name in [
            "a.py",
            "a b/gr\u{f6}\u{df}e#1?.py",
            "100%25.py",
            "\u{1f680}.py",
            "a+b&c.py",
        ] {
            let path = folder.join(name);
            assert_eq!(to_path(&from_path(&path)).as_ref(), Some(&path));
        }
    }

    #[test]
    fn forms_of_an_address() {
        let to = |uri: &str| to_path(uri).map(|path| path.to_str().unwrap().to_owned());
        if cfg!(windows) {
            assert_eq!(
                from_path(Path::new(r"C:\a b\c.py")),
                "file:///C:/a%20b/c.py"
            );
            assert_eq!(from_path(Path::new(r"\\?\C:\a")), "file:///C:/a");
            assert_eq!(from_path(Path::new(r"\\pc\a\b.py")), "file://pc/a/b.py");
            assert_eq!(from_path(Path::new(r"\\?\UNC\pc\a")), "file://pc/a");
            assert_eq!(to("file:///c%3A/a/b.py").unwrap(), r"C:\a\b.py");
            assert_eq!(to("file://pc/a/b.py").unwrap(), r"\\pc\a\b.py");
        } else {
            assert_eq!(
                from_path(Path::new("/a b/c:d.py")),
                "file:///a%20b/c%3Ad.py"
            );
            assert_eq!(to("file:///a:b").unwrap(), "/a:b");
            assert_eq!(to("file:///a%zz%").unwrap(), "/a%zz%");
            assert_eq!(to("file://pc/a"), None);
        }
        for other in ["untitled:1", "https://a.b/c", "file:///%FF", "/a.py"] {
            assert_eq!(to(other), None, "{other}");
        }
    }
}
