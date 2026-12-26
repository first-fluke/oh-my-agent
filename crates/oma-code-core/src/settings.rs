//! Git's settings, as far as somebody here needs them.

use std::env;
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

/// Where a user has settings and rules for all repositories: the home folder, and the one that Git has beside those of
/// other programs.
pub(crate) fn folders() -> Option<[PathBuf; 2]> {
    let home = env::home_dir()?;
    let others = env::var_os("XDG_CONFIG_HOME").filter(|folder| !folder.is_empty());
    let others = others.map_or_else(|| home.join(".config"), PathBuf::from);
    Some([home, others.join("git")])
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
    use super::*;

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
