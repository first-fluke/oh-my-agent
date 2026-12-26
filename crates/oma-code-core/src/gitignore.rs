//! The rules in files like `.gitignore`, as Git reads them.
//!
//! A line stays as it is, and is compared with a path when one comes. Git does the same. Most lines are a name or the
//! end of one, and a folder has a few dozen: to make regular expressions of them, for all folders of a project, takes
//! more memory than the list of its files.

use std::path::{Path, PathBuf};
use std::{env, fs};

use memchr::{memchr, memrchr};

/// The rules of one file.
#[derive(Debug, Default)]
pub(crate) struct Gitignore {
    text: Vec<u8>,
    lines: Vec<Line>,
}

#[derive(Debug, Clone, Copy)]
struct Line {
    /// Where the pattern stands in the text, without `!` in front of it and without a slash at its ends.
    from: u32,
    to: u32,
    /// So many bytes at its beginning mean only themselves.
    plain: u32,
    /// How everything begins and ends that fits, or 0 for any byte. A look at these is enough for most lines.
    first: u8,
    last: u8,
    /// With `!` in front: what fits is not ignored.
    is_not: bool,
    /// With a slash at the end.
    of_folders: bool,
    /// Without any other slash: it is compared with a name and not with a path.
    of_names: bool,
}

/// Does a sign mean something else than itself?
fn is_special(byte: u8) -> bool {
    matches!(byte, b'*' | b'?' | b'[' | b'\\')
}

impl Gitignore {
    /// Those in this file, or none when it cannot be read.
    pub(crate) fn read(file: &Path) -> Self {
        Self::new(fs::read(file).unwrap_or_default())
    }

    /// Those that a user has for all repositories.
    pub(crate) fn of_user() -> Self {
        let home = env::home_dir();
        let config = env::var_os("XDG_CONFIG_HOME").filter(|folder| !folder.is_empty());
        let config = config.map(PathBuf::from);
        let config = config.or_else(|| Some(home.as_ref()?.join(".config")));
        let in_home = home.as_ref().map(|home| home.join(".gitconfig"));
        let others = config.as_ref().map(|config| config.join("git/config"));
        let settings = in_home.into_iter().chain(others);
        let named = |file: PathBuf| excludes_file(&fs::read(file).ok()?, home.as_deref());
        let file = settings.filter_map(named).next();
        let file = file.or_else(|| Some(config?.join("git/ignore")));
        file.map_or_else(Self::default, |file| Self::read(&file))
    }

    fn new(text: Vec<u8>) -> Self {
        let mut lines = Vec::new();
        let mut from = if text.starts_with(b"\xEF\xBB\xBF") {
            3
        } else {
            0
        };
        while from < text.len() {
            let to = memchr(b'\n', &text[from..]).map_or(text.len(), |at| from + at);
            lines.extend(Line::read(&text, from, to));
            from = to + 1;
        }
        Self { text, lines }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Is this path ignored? The last line that fits says it. The path begins in the folder of the file.
    pub(crate) fn ignore(&self, path: &str, is_folder: bool) -> Option<bool> {
        let path = path.as_bytes();
        let name = &path[memrchr(b'/', path).map_or(0, |slash| slash + 1)..];
        let (&begin, &last) = (path.first()?, path.last()?);
        let first = name.first().copied().unwrap_or_default();
        let fits = |line: &&Line| {
            let (what, first) = if line.of_names {
                (name, first)
            } else {
                (path, begin)
            };
            (line.first == first || line.first == 0)
                && (line.last == last || line.last == 0)
                && (is_folder || !line.of_folders)
                && line.fits(&self.text[line.from as usize..line.to as usize], what)
        };
        self.lines.iter().rfind(fits).map(|line| !line.is_not)
    }
}

impl Line {
    fn read(text: &[u8], mut from: usize, mut to: usize) -> Option<Self> {
        if text[from..to].ends_with(b"\r") {
            to -= 1;
        }
        if text[from..to].starts_with(b"#") {
            return None;
        }
        to = from + without_spaces(&text[from..to]);
        let is_not = text[from..to].starts_with(b"!");
        from += usize::from(is_not);
        let of_folders = text[from..to].ends_with(b"/");
        to -= usize::from(of_folders);
        let of_names = !text[from..to].contains(&b'/');
        from += usize::from(text[from..to].starts_with(b"/"));
        let pattern = &text[from..to];
        let plain = pattern.iter().position(|&byte| is_special(byte));
        let (&first, &last) = (pattern.first()?, pattern.last()?);
        // Behind these the last sign can belong to another one.
        let is_open = pattern.iter().any(|byte| matches!(byte, b'[' | b'\\'));
        Some(Self {
            from: u32::try_from(from).ok()?,
            to: u32::try_from(to).ok()?,
            plain: plain.unwrap_or(pattern.len()) as u32,
            first: if is_special(first) { 0 } else { first },
            last: if is_open || is_special(last) { 0 } else { last },
            is_not,
            of_folders,
            of_names,
        })
    }

    fn fits(&self, pattern: &[u8], what: &[u8]) -> bool {
        let plain = self.plain as usize;
        if !what.starts_with(&pattern[..plain]) {
            return false;
        }
        match &pattern[plain..] {
            [] => what.len() == plain,
            // By far the most frequent form: `*.log`.
            [b'*', end @ ..] if self.of_names && !end.iter().any(|&byte| is_special(byte)) => {
                what[plain..].ends_with(end)
            }
            _ => {
                // What stands in front of two stars says what they mean.
                let from = plain.saturating_sub(1);
                compare(&pattern[from..], &what[from..], !self.of_names) == Fit::Yes
            }
        }
    }
}

/// How long a line is without the spaces at its end. One behind a backslash counts.
fn without_spaces(line: &[u8]) -> usize {
    let (mut at, mut end) = (0, 0);
    while let Some(&byte) = line.get(at) {
        at += if byte == b'\\' { 2 } else { 1 };
        if byte != b' ' {
            end = at.min(line.len());
        }
    }
    end
}

/// The value of `core.excludesFile` in Git's settings.
fn excludes_file(settings: &[u8], home: Option<&Path>) -> Option<PathBuf> {
    let settings = String::from_utf8_lossy(settings);
    let value = settings.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        let is_it = name.trim().eq_ignore_ascii_case("excludesfile");
        is_it.then(|| value.trim().trim_matches('"').trim())
    });
    let value = value.filter(|value| !value.is_empty())?;
    match (value.strip_prefix('~'), home) {
        (Some(rest), Some(home))
            if rest.is_empty() || rest.starts_with(std::path::is_separator) =>
        {
            Some(home.join(rest.trim_start_matches(std::path::is_separator)))
        }
        _ => Some(PathBuf::from(value)),
    }
}

/// Does a pattern fit?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fit {
    Yes,
    No,
    /// Nor would it if a star in front of it took more, unless it took a slash as well.
    NotInThisFolder,
    /// Nor would it if a star in front of it took more.
    Never,
}

/// Compares a pattern as `wildmatch` in Git does. In a path only `**` takes a slash.
fn compare(pattern: &[u8], text: &[u8], is_path: bool) -> Fit {
    let (mut p, mut t) = (0, 0);
    while let Some(&sign) = pattern.get(p) {
        if sign == b'*' {
            let before = p.checked_sub(1).map(|before| pattern[before]);
            let mut takes_slash = !is_path;
            p += 1;
            if pattern.get(p) == Some(&b'*') {
                while pattern.get(p) == Some(&b'*') {
                    p += 1;
                }
                let behind = &pattern[p..];
                let is_end = behind.is_empty() || behind[0] == b'/' || behind.starts_with(b"\\/");
                if is_path && matches!(before, None | Some(b'/')) && is_end {
                    // `a/**/b` fits `a/b` as well.
                    if behind.starts_with(b"/")
                        && compare(&behind[1..], &text[t..], is_path) == Fit::Yes
                    {
                        return Fit::Yes;
                    }
                    takes_slash = true;
                }
            }
            let rest = &text[t..];
            let slash = memchr(b'/', rest);
            let Some(&next) = pattern.get(p) else {
                let is_all = takes_slash || slash.is_none();
                return if is_all {
                    Fit::Yes
                } else {
                    Fit::NotInThisFolder
                };
            };
            if !takes_slash && next == b'/' {
                // It takes the rest of this name.
                let Some(slash) = slash else {
                    return Fit::Never;
                };
                t += slash + 1;
                p += 1;
                continue;
            }
            return behind_star(&pattern[p..], rest, is_path, takes_slash);
        }
        let Some(&byte) = text.get(t) else {
            return Fit::Never;
        };
        let fits = match sign {
            b'?' => !(is_path && byte == b'/'),
            b'[' => match one_of(&pattern[p + 1..], byte) {
                Some((fits, length)) => {
                    p += length;
                    fits && !(is_path && byte == b'/')
                }
                None => return Fit::Never,
            },
            b'\\' => {
                p += 1;
                pattern.get(p) == Some(&byte)
            }
            _ => sign == byte,
        };
        if !fits {
            return Fit::No;
        }
        p += 1;
        t += 1;
    }
    if t == text.len() { Fit::Yes } else { Fit::No }
}

/// What follows a star, compared from each place to which the star can go.
fn behind_star(pattern: &[u8], text: &[u8], is_path: bool, takes_slash: bool) -> Fit {
    let mut t = 0;
    while t < text.len() {
        if !is_special(pattern[0]) {
            let ends = |&byte: &u8| byte == pattern[0] || (byte == b'/' && !takes_slash);
            let found = text[t..].iter().position(ends);
            t = found.map_or(text.len(), |at| t + at);
            if text.get(t) != Some(&pattern[0]) {
                return if takes_slash {
                    Fit::Never
                } else {
                    Fit::NotInThisFolder
                };
            }
        }
        match compare(pattern, &text[t..], is_path) {
            Fit::No if !takes_slash && text[t] == b'/' => return Fit::NotInThisFolder,
            Fit::No => {}
            Fit::NotInThisFolder if takes_slash => {}
            fit => return fit,
        }
        t += 1;
    }
    Fit::Never
}

/// Is this byte one of those in the brackets? Also how long they are, with the closing one. Nothing without that.
fn one_of(pattern: &[u8], byte: u8) -> Option<(bool, usize)> {
    let is_not = matches!(pattern.first(), Some(b'!' | b'^'));
    let mut p = usize::from(is_not);
    let mut fits = false;
    // Where a range can begin.
    let mut before = None;
    loop {
        let mut sign = *pattern.get(p)?;
        let behind = &pattern[p + 1..];
        if sign == b'\\' {
            p += 1;
            sign = *pattern.get(p)?;
            fits |= sign == byte;
            before = Some(sign);
        } else if let (b'-', Some(from), Some(&(mut to))) = (sign, before, behind.first())
            && to != b']'
        {
            p += 1;
            if to == b'\\' {
                p += 1;
                to = *pattern.get(p)?;
            }
            fits |= from <= byte && byte <= to;
            before = None;
        } else if let (b'[', Some(b':')) = (sign, behind.first())
            && let Some(name) = behind[1..].split(|&byte| byte == b']').next()
            && let Some(class) = name.strip_suffix(b":")
        {
            fits |= is_in_class(byte, class)?;
            p += name.len() + 2;
            before = None;
        } else {
            fits |= sign == byte;
            before = Some(sign);
        }
        p += 1;
        if pattern.get(p) == Some(&b']') {
            return Some((fits != is_not, p + 1));
        }
    }
}

/// The names of `[:digit:]` and others.
fn is_in_class(byte: u8, class: &[u8]) -> Option<bool> {
    Some(match class {
        b"alnum" => byte.is_ascii_alphanumeric(),
        b"alpha" => byte.is_ascii_alphabetic(),
        b"blank" => matches!(byte, b' ' | b'\t'),
        b"cntrl" => byte.is_ascii_control(),
        b"digit" => byte.is_ascii_digit(),
        b"graph" => byte.is_ascii_graphic(),
        b"lower" => byte.is_ascii_lowercase(),
        b"print" => byte.is_ascii_graphic() || byte == b' ',
        b"punct" => byte.is_ascii_punctuation(),
        b"space" => byte.is_ascii_whitespace(),
        b"upper" => byte.is_ascii_uppercase(),
        b"xdigit" => byte.is_ascii_hexdigit(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What these lines say about a path. A folder has a slash at its end.
    fn ask(lines: &str, path: &str) -> Option<bool> {
        let rules = Gitignore::new(lines.as_bytes().to_vec());
        rules.ignore(path.trim_end_matches('/'), path.ends_with('/'))
    }

    /// Each line with paths that fit and others that do not. `rules_mean_what_git_says` compares many more with Git.
    #[test]
    fn what_fits_a_line() {
        let cases = [
            ("a.log", "a.log b/a.log a.log/", "a.logs xa.log"),
            ("*.log", "a.log b/a.log .log", "a.log.b"),
            ("a*.log", "a.log b/ab.log", "b.log"),
            ("*", "a a/b", ""),
            ("gen/", "gen/ a/gen/", "gen a/gen"),
            ("/a", "a a/", "b/a"),
            ("/a/", "a/", "a b/a/"),
            ("b/a", "b/a", "a c/b/a b/ab"),
            ("b/*.a", "b/x.a b/.a", "b/x/y.a"),
            ("b/*/c", "b/x/c", "b/c b/x/y/c"),
            ("/*", "a", "a/b"),
            ("**/a/b", "a/b x/y/a/b", "a/x/b"),
            ("a/**/b", "a/b a/x/b a/x/y/b", "x/a/b ab"),
            ("a/**", "a/x a/x/y", "a/"),
            ("a**b", "ab a.b x/ab", "a/b"),
            ("a**/b", "a/b ax/b", "ab a/x/b"),
            ("a?c", "abc a.c", "ac abbc"),
            ("a/?", "a/b", "a/ a/bc"),
            ("[ab]c", "ac bc", "cc c"),
            ("[!ab]c", "cc .c", "ac c"),
            ("[^a-c]", "d .", "b"),
            ("[]a]", "] a", "[ b"),
            (r"[\]a]", "] a", r"\"),
            ("[[:digit:]a-]", "7 a -", "b :"),
            ("[[:x]", "[ : x", "y"),
            ("a[/]b", "", "a/b"),
            ("*.{a,b}", "x.{a,b}", "x.a x.b"),
            ("[a", "", "[a a"),
            ("[[:letter:]]", "", "a"),
            (r"\#a", "#a", "a"),
            (r"\!a", "!a", "a"),
            (r"a\*", "a*", "ab"),
            (r"a\", "", r"a a\"),
            ("a\r\n", "a", ""),
            ("\u{feff}a", "a", ""),
            ("a  ", "a", ""),
            ("# a\n\n!\n/\n  ", "", "a #"),
        ];
        for (line, fit, others) in cases {
            let ignored = |paths: &str, expected| {
                for path in paths.split_whitespace() {
                    assert_eq!(ask(line, path), expected, "{line} {path}");
                }
            };
            ignored(fit, Some(true));
            ignored(others, None);
        }
        assert_eq!(ask(r"a\ ", "a "), Some(true));
    }

    #[test]
    fn the_last_line_that_fits_counts() {
        assert_eq!(ask("*.log\n!a.log", "a.log"), Some(false));
        assert_eq!(ask("!a.log\n*.log", "a.log"), Some(true));
        assert_eq!(ask("*.log\n!a.log/", "a.log"), Some(true));
    }

    #[test]
    fn the_file_that_a_user_has_for_all_repositories() {
        let home = Path::new("/home/me");
        let file = |settings: &str| excludes_file(settings.as_bytes(), Some(home));
        let is = |path: &str| Some(PathBuf::from(path));
        let settings = "[user]\n\tname = me\n[core]\n\texcludesFile = ~/my ignore\n";
        assert_eq!(file(settings), Some(home.join("my ignore")));
        assert_eq!(
            file("[core]\nexcludesfile=\"/etc/ignore\""),
            is("/etc/ignore")
        );
        assert_eq!(file("[core]\nexcludesfile = ~you/x"), is("~you/x"));
        assert_eq!(file("[core]\n# excludesfile = /x\nexcludesfile ="), None);
    }
}
