//! Paths as this crate has them: absolute, with `/` on every system, and nothing to resolve in them.

use std::borrow::Cow;
use std::fmt::Write;
use std::path::Path;

/// From a path of the system.
pub fn from_system(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        let text = text.replace('\\', "/");
        // The form of paths without links; without this beginning it means the same.
        let plain = text.strip_prefix("//?/").filter(|rest| has_drive(rest));
        normal(plain.unwrap_or(&text), "")
    } else {
        normal(&text, "")
    }
}

/// As the system writes it.
pub fn to_system(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\")
    } else {
        path.to_owned()
    }
}

/// From `file:///…`. Nothing for any other address.
pub fn from_uri(uri: &str) -> Option<String> {
    let path = decoded(uri.strip_prefix("file://")?);
    Some(match path.strip_prefix('/') {
        // `file:///C:/x` has the path `/C:/x`.
        Some(local) if has_drive(local) => normal(local, ""),
        Some(_) => normal(&path, ""),
        // `file://server/x` is a folder of another computer.
        None => normal(&format!("//{path}"), ""),
    })
}

/// `file:///…` for a path.
pub fn to_uri(path: &str) -> String {
    let mut uri = String::from(if path.starts_with("//") {
        "file:"
    } else if has_drive(path) {
        "file:///"
    } else {
        "file://"
    });
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/:-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}

/// The path that `relative` means when it is written in this folder. It may also be absolute.
pub fn join(folder: &str, relative: &str) -> String {
    if relative.starts_with('/') || has_drive(relative) {
        normal(relative, "")
    } else {
        normal(folder, relative)
    }
}

/// The folder that a file lies in, without a slash at its end.
pub fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Does a path lie in this folder, or is it the folder itself?
pub fn is_within(path: &str, folder: &str) -> bool {
    let rest = path.strip_prefix(folder);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The deepest folder that holds both of these.
pub fn common<'p>(one: &'p str, other: &str) -> &'p str {
    let above = |path: &&'p str| (!path.is_empty()).then(|| folder(path));
    let mut folders = std::iter::successors(Some(one), above);
    let common = folders.find(|folder| is_within(other, folder));
    common.unwrap_or_default()
}

/// Both paths one behind the other, without `.`, `..` and slashes that say nothing. The drive of Windows gets its usual
/// large letter.
fn normal(path: &str, relative: &str) -> String {
    let mut out = String::with_capacity(path.len() + relative.len() + 2);
    let rest = if has_drive(path) {
        out.push_str(&path[..2]);
        out.make_ascii_uppercase();
        &path[2..]
    } else if let Some(rest) = path.strip_prefix("//") {
        out.push('/');
        rest
    } else {
        path
    };
    let begin = out.len();
    for part in rest.split('/').chain(relative.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                let end = out[begin..].rfind('/').unwrap_or_default();
                out.truncate(begin + end);
            }
            name => {
                out.push('/');
                out.push_str(name);
            }
        }
    }
    out
}

/// Is this an address like `http://…`, and no path?
pub fn has_scheme(uri: &str) -> bool {
    let scheme = uri.split_once(':').map(|(scheme, _)| scheme);
    scheme.is_some_and(|scheme| scheme.bytes().all(|c| c.is_ascii_alphanumeric()))
}

fn has_drive(path: &str) -> bool {
    cfg!(any(windows, test))
        && matches!(path.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic())
}

/// `%20` and its like, as they stand in addresses.
pub fn decoded(text: &str) -> Cow<'_, str> {
    if !text.contains('%') {
        return Cow::Borrowed(text);
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let digit = |n: usize| (*bytes.get(at + n)? as char).to_digit(16);
        if bytes[at] == b'%'
            && let (Some(high), Some(low)) = (digit(1), digit(2))
        {
            out.push((high * 16 + low) as u8);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_of_files() {
        assert_eq!(from_uri("file:///a/b%20c/../d").as_deref(), Some("/a/d"));
        assert_eq!(from_uri("file:///a/b%20c/").as_deref(), Some("/a/b c"));
        assert_eq!(from_uri("file:///c:/x/y").as_deref(), Some("C:/x/y"));
        assert_eq!(from_uri("file://server/x").as_deref(), Some("//server/x"));
        assert_eq!(from_uri("../x"), None);
        assert_eq!(to_uri("/a/b c%"), "file:///a/b%20c%25");
        assert_eq!(to_uri("C:/x"), "file:///C:/x");
        assert_eq!(to_uri("//server/x"), "file://server/x");
        assert_eq!(decoded("100%"), "100%");
        assert_eq!(decoded("%C3%BC%zz"), "\u{fc}%zz");
    }

    #[test]
    fn relative_paths() {
        assert_eq!(join("/a/b", "../c/./d.dart"), "/a/c/d.dart");
        assert_eq!(join("/a/b", "/x//y"), "/x/y");
        assert_eq!(join("C:/a", "b"), "C:/a/b");
        assert_eq!(join("C:/a", "d:/b"), "D:/b");
        assert_eq!(join("//server/x", "../y"), "//server/y");
        assert_eq!(join("/a", "../../b"), "/b");
        assert_eq!(join("/a/b/", "./"), "/a/b");
        assert_eq!(folder("/a/b.dart"), "/a");
        assert_eq!(folder("/a"), "");
    }

    #[test]
    fn folders_that_hold_others() {
        assert_eq!(common("/a/b/c", "/a/b/d/e"), "/a/b");
        assert_eq!(common("/a/b", "/a/b/c"), "/a/b");
        assert_eq!(common("/a/b/c", "/a/b"), "/a/b");
        assert_eq!(common("/a/bc", "/a/b"), "/a");
        assert_eq!(common("/a", "/b"), "");
    }
}
