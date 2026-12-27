//! Git's settings, as far as somebody here needs them.

use std::env;
use std::ffi::OsString;
use std::iter::Peekable;
use std::path::{Path, PathBuf};
use std::str::Chars;

/// A setting. Its section stands here without what is in quotes behind the name, and both names in small letters.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Setting {
    pub(crate) section: String,
    pub(crate) name: String,
    pub(crate) value: String,
}

/// Where a user has settings and rules for all repositories.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct User {
    pub(crate) home: PathBuf,
    /// The folders that Git has beside those of other programs. The first one that has a file counts for it.
    own: Vec<PathBuf>,
}

impl User {
    pub(crate) fn find() -> Option<Self> {
        let set = |name: &str| env::var_os(name).filter(|value| !value.is_empty());
        let home = if cfg!(windows) { home(set) } else { None };
        Some(Self::with(home.or_else(env::home_dir)?, set))
    }

    /// `set` gives the variables that are not empty.
    pub(crate) fn with(home: PathBuf, set: impl Fn(&str) -> Option<OsString>) -> Self {
        let own = match set("XDG_CONFIG_HOME").map(PathBuf::from) {
            Some(others) => vec![others.join("git")],
            None => {
                let usual = home.join(".config").join("git");
                let of_windows = set("APPDATA").filter(|_| cfg!(windows));
                let of_windows = of_windows.map(|folder| PathBuf::from(folder).join("Git"));
                of_windows.into_iter().chain([usual]).collect()
            }
        };
        Self { home, own }
    }

    /// The file of this name that Git has beside those of other programs, also when there is none.
    pub(crate) fn file(&self, name: &str) -> PathBuf {
        let mut files: Vec<_> = self.own.iter().map(|folder| folder.join(name)).collect();
        let first = files.iter().position(|file| file.exists());
        files.swap_remove(first.unwrap_or(files.len() - 1))
    }
}

/// The home folder on Windows, as Git finds it. Nothing when it is the usual one.
fn home(set: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    if let Some(home) = set("HOME") {
        return Some(home.into());
    }
    // It can lie on another computer, which is not always there.
    let mut home = set("HOMEDRIVE")?;
    home.push(set("HOMEPATH")?);
    // Services have this one, in which nobody has settings.
    let system = set("SystemRoot").map(|system| PathBuf::from(system).join("system32"));
    let is_of_system = system.is_some_and(|system| home.eq_ignore_ascii_case(system));
    let home = PathBuf::from(home);
    (!is_of_system && home.is_dir()).then_some(home)
}

/// The settings in a text, in their order. Nothing when Git could not read it either.
pub(crate) fn parse(text: &[u8]) -> Option<Vec<Setting>> {
    let text = String::from_utf8_lossy(text).replace("\r\n", "\n");
    let mut signs = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut section = String::new();
    let mut all = Vec::new();
    while let Some(sign) = signs.next() {
        match sign {
            '#' | ';' => signs
                .by_ref()
                .take_while(|sign| *sign != '\n')
                .for_each(drop),
            '[' => {
                section = word(&mut signs);
                let mut in_quotes = false;
                loop {
                    match signs.next()? {
                        ']' if !in_quotes => break,
                        '"' => in_quotes = !in_quotes,
                        '\\' => drop(signs.next()?),
                        _ => {}
                    }
                }
            }
            _ if sign.is_whitespace() => {}
            _ if !sign.is_ascii_alphabetic() => return None,
            _ => {
                let name = sign.to_ascii_lowercase().to_string() + &word(&mut signs);
                while signs.next_if(|sign| matches!(sign, ' ' | '\t')).is_some() {}
                // Without a value it means yes.
                let value = match signs.next() {
                    Some('=') => value(&mut signs)?,
                    None | Some('\n') => continue,
                    Some(_) => return None,
                };
                all.push(Setting {
                    section: section.clone(),
                    name,
                    value,
                });
            }
        }
    }
    Some(all)
}

fn word(signs: &mut Peekable<Chars<'_>>) -> String {
    let next = || signs.next_if(|sign| sign.is_ascii_alphanumeric() || matches!(sign, '-' | '.'));
    let word: String = std::iter::from_fn(next).collect();
    word.to_ascii_lowercase()
}

/// What stands behind `=`: up to the end of the line, which a backslash can move into the next one.
fn value(signs: &mut Peekable<Chars<'_>>) -> Option<String> {
    let mut value = String::new();
    let mut in_quotes = false;
    // Spaces at the end do not count.
    let mut length = 0;
    loop {
        match signs.next().unwrap_or('\n') {
            '\n' if in_quotes => return None,
            '\n' => break,
            '#' | ';' if !in_quotes => {
                signs
                    .by_ref()
                    .take_while(|sign| *sign != '\n')
                    .for_each(drop);
                break;
            }
            '"' => in_quotes = !in_quotes,
            '\\' => match signs.next()? {
                '\n' => continue,
                sign @ ('"' | '\\') => value.push(sign),
                't' => value.push('\t'),
                'n' => value.push('\n'),
                'b' => value.push('\u{8}'),
                _ => return None,
            },
            sign if sign.is_whitespace() && !in_quotes => {
                if !value.is_empty() {
                    value.push(sign);
                }
                continue;
            }
            sign => value.push(sign),
        }
        length = value.len();
    }
    value.truncate(length);
    Some(value)
}

/// The file that a value names. Nothing when only Git knows the folder, as for `~name` and `%(prefix)`.
pub(crate) fn file(value: &str, home: &Path) -> Option<PathBuf> {
    match value.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with(std::path::is_separator) => {
            Some(home.join(rest.trim_start_matches(std::path::is_separator)))
        }
        _ => (!value.starts_with(['~', '%'])).then(|| PathBuf::from(value)),
    }
}

#[cfg(test)]
mod tests {
    use std::path::MAIN_SEPARATOR_STR;

    use super::*;
    use crate::testing::Project;

    #[test]
    fn settings_as_git_reads_them() {
        let all = |text: &str| {
            let all = parse(text.as_bytes())?.into_iter();
            let all = all.map(|one| format!("{}.{}={}", one.section, one.name, one.value));
            Some(all.collect::<Vec<_>>())
        };
        for (text, expected) in [
            ("", vec![]),
            (
                "[Core]\n\tAttributesFile = ~/a b  \n",
                vec!["core.attributesfile=~/a b"],
            ),
            ("\u{feff}[a] b=c\r\n[d]\r\n", vec!["a.b=c"]),
            ("[a \"b ] \\\" c\"]\nd = e", vec!["a.d=e"]),
            (
                "[a]\nb\nc = d # e\n; f = g\n#[h]\ni=\n",
                vec!["a.c=d", "a.i="],
            ),
            (
                "[a]\nb = \"c # d\" ; e\nf = \"  g\\t\"  h\n",
                vec!["a.b=c # d", "a.f=  g\t  h"],
            ),
            ("[a]\nb = c\\\n  d\\\\e\nf=g", vec!["a.b=c  d\\e", "a.f=g"]),
        ] {
            assert_eq!(
                all(text),
                Some(expected.into_iter().map(str::to_owned).collect()),
                "{text}"
            );
        }
        for broken in [
            "[a",
            "[a]\nb = \"c\n",
            "[a]\nb = c\\d",
            "[a]\nb c",
            "[a]\n=b",
            "[a]\n1=b",
        ] {
            assert_eq!(all(broken), None, "{broken}");
        }
    }

    /// With another home folder than the usual one, and with settings in the folder for programs of Windows.
    #[test]
    fn the_places_of_a_user() {
        let project = Project::new(&[
            ("home/a", ""),
            ("app/Git/config", ""),
            ("other/git/ignore", ""),
            ("win/system32/a", ""),
        ]);
        let root = project.root().path();
        let set = |variables: &'static [(&str, &str)]| {
            move |name: &str| {
                let value = variables.iter().find(|(known, _)| *known == name)?.1;
                Some(root.join(value).into_os_string())
            }
        };
        let file = |variables, name| {
            let user = User::with(root.join("home"), set(variables));
            let file = user.file(name);
            let file = file.strip_prefix(root).unwrap().to_str().unwrap();
            file.replace('\\', "/")
        };
        assert_eq!(file(&[], "config"), "home/.config/git/config");
        let other = &[("XDG_CONFIG_HOME", "other"), ("APPDATA", "app")];
        assert_eq!(file(other, "config"), "other/git/config");
        assert_eq!(file(other, "ignore"), "other/git/ignore");
        // Each file for itself, and only on Windows.
        let place = match cfg!(windows) {
            true => "app/Git/config",
            false => "home/.config/git/config",
        };
        let app = &[("APPDATA", "app")];
        assert_eq!(file(app, "config"), place);
        assert_eq!(file(app, "ignore"), "home/.config/git/ignore");

        let home = |home: Option<&str>, path: &str| {
            let (home, path) = (
                home.map(OsString::from),
                path.replace('/', MAIN_SEPARATOR_STR),
            );
            super::home(|name: &str| match name {
                "HOME" => home.clone(),
                "HOMEDRIVE" => Some(root.into()),
                "HOMEPATH" => Some(path.clone().into()),
                "SystemRoot" => Some(root.join("win").into()),
                _ => None,
            })
        };
        // Git believes this one also when it is not there.
        assert_eq!(home(Some("/no"), "/home"), Some("/no".into()));
        assert_eq!(home(None, "/home"), Some(root.join("home")));
        assert_eq!(home(None, "/gone"), None);
        assert_eq!(home(None, "/win/system32"), None);
        assert_eq!(home(None, "/win/System32"), None);
        assert_eq!(super::home(|_| None), None);
    }

    #[test]
    fn the_file_that_a_value_names() {
        let home = Path::new("/home/me");
        let is = |value: &str| file(value, home).map(|file| file.display().to_string());
        assert_eq!(is("~/a b").as_deref(), home.join("a b").to_str());
        assert_eq!(is("/a").as_deref(), Some("/a"));
        assert_eq!(is("a/b").as_deref(), Some("a/b"));
        assert_eq!(is("~you/a"), None);
        assert_eq!(is("%(prefix)/a"), None);
    }
}
