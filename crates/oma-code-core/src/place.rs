//! Where something stands: a path inside the project, a line and a column.

use std::fmt;
use std::sync::Arc;

use serde::ser::SerializeStruct as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

/// A file or folder of the project: relative to the root, with `/` on every system, without `.` and `..`.
///
/// The root itself is the empty path; it is written as `.`.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectPath(Arc<str>);

/// This text is no path inside the project: it is absolute, or `..` leads out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidPath {
    pub path: String,
    pub why: &'static str,
}

impl ProjectPath {
    /// The root of the project.
    pub fn root() -> Self {
        Self(Arc::from(""))
    }

    /// From a path as a walk over the disk puts it together: relative, with `/`, nothing to resolve.
    pub(crate) fn of_disk(path: &str) -> Self {
        Self(Arc::from(path))
    }

    /// Reads a relative path. `a/./b/../c` becomes `a/c`; what leads out of the project is refused.
    /// On Windows a backslash separates folders, too.
    ///
    /// # Errors
    /// The path is absolute or leads out of the project.
    pub fn new(text: &str) -> Result<Self, InvalidPath> {
        Self::root().join(text)
    }

    /// The path that `relative` means when it is written in this folder.
    ///
    /// # Errors
    /// The path is absolute or leads out of the project.
    pub fn join(&self, relative: &str) -> Result<Self, InvalidPath> {
        let invalid = |why| InvalidPath {
            path: relative.to_owned(),
            why,
        };
        let separator = |c: char| c == '/' || (cfg!(windows) && c == '\\');
        if relative.starts_with(separator) || (cfg!(windows) && has_drive(relative)) {
            return Err(invalid("it is not relative to the root of the project"));
        }
        let mut parts: Vec<&str> = self.0.split('/').filter(|part| !part.is_empty()).collect();
        for part in relative.split(separator) {
            match part {
                "" | "." => {}
                ".." => {
                    parts
                        .pop()
                        .ok_or_else(|| invalid("it leads out of the project"))?;
                }
                name => parts.push(name),
            }
        }
        Ok(Self(Arc::from(parts.join("/"))))
    }

    /// As it is written in questions and answers, except that the root is empty here.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    /// The last part: `cart.ts` of `src/cart.ts`.
    pub fn name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or_default()
    }

    /// The folder it lies in; the root for what lies at the top, and for the root itself.
    pub fn folder(&self) -> Self {
        Self(Arc::from(self.0.rsplit_once('/').map_or("", |(at, _)| at)))
    }

    /// What follows the last dot of the name: `ts` of `cart.d.ts`, nothing for `.gitignore`.
    pub fn extension(&self) -> Option<&str> {
        let (stem, extension) = self.name().rsplit_once('.')?;
        (!stem.is_empty()).then_some(extension)
    }

    /// Is this the folder, or does it lie somewhere below it?
    pub fn is_within(&self, folder: &Self) -> bool {
        folder.is_root()
            || self
                .0
                .strip_prefix(&*folder.0)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

fn has_drive(path: &str) -> bool {
    matches!(path.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic())
}

impl fmt::Display for ProjectPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.is_root() { "." } else { &self.0 })
    }
}

impl fmt::Debug for ProjectPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string())
    }
}

impl Serialize for ProjectPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ProjectPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl fmt::Display for InvalidPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is no path of the project: {}", self.path, self.why)
    }
}

impl std::error::Error for InvalidPath {}

/// A place in a text as an editor shows it: line and column count from 1, and a column is one
/// character (a Unicode code point; a tab is one).
///
/// Compilers count differently, most of them from 0 and in UTF-16 units. [`SourceText`] translates.
///
/// [`SourceText`]: crate::SourceText
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct Position {
    line: u32,
    column: u32,
}

impl Position {
    /// The first character of a text.
    pub const START: Self = Self { line: 1, column: 1 };

    /// From numbers that count from 1. Nothing when one of them is 0.
    pub fn new(line: u32, column: u32) -> Option<Self> {
        (line > 0 && column > 0).then_some(Self { line, column })
    }

    /// From numbers that count from 0.
    pub fn from_zero(row: u32, column: u32) -> Self {
        Self {
            line: row.saturating_add(1),
            column: column.saturating_add(1),
        }
    }

    pub fn line(self) -> u32 {
        self.line
    }

    pub fn column(self) -> u32 {
        self.column
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

/// A stretch of a text. `to` is the place behind its last character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub from: Position,
    pub to: Position,
}

impl Serialize for Span {
    /// As `line`, `column`, `endLine` and `endColumn`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("Span", 4)?;
        fields.serialize_field("line", &self.from.line)?;
        fields.serialize_field("column", &self.from.column)?;
        fields.serialize_field("endLine", &self.to.line)?;
        fields.serialize_field("endColumn", &self.to.column)?;
        fields.end()
    }
}

/// A place in a file of the project.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct Place {
    pub path: ProjectPath,
    #[serde(flatten)]
    pub at: Position,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.path, self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    #[test]
    fn a_path_has_one_spelling() {
        assert_eq!(path("./src//a/../b.ts").as_str(), "src/b.ts");
        assert_eq!(path("src/"), path("src"));
        assert_eq!(path("a/.."), ProjectPath::root());
        assert_eq!(ProjectPath::root().to_string(), ".");
        assert_eq!(path("."), ProjectPath::root());
    }

    #[test]
    fn a_path_stays_inside() {
        for outside in ["..", "a/../../b", "/etc/passwd"] {
            assert!(ProjectPath::new(outside).is_err(), "{outside:?}");
        }
        assert_eq!(path("a/b").join("../c.ts").unwrap(), path("a/c.ts"));
        assert!(path("a").join("../../c.ts").is_err());
    }

    #[test]
    fn a_backslash_separates_folders_on_windows_only() {
        if cfg!(windows) {
            assert_eq!(path(r"src\a.ts"), path("src/a.ts"));
            assert!(ProjectPath::new(r"C:\a.ts").is_err());
            assert!(ProjectPath::new("C:/a.ts").is_err());
        } else {
            assert_eq!(path(r"src\a.ts").name(), r"src\a.ts");
        }
    }

    #[test]
    fn parts_of_a_path() {
        let file = path("src/cart.d.ts");
        assert_eq!(file.name(), "cart.d.ts");
        assert_eq!(file.extension(), Some("ts"));
        assert_eq!(file.folder(), path("src"));
        assert_eq!(file.folder().folder(), ProjectPath::root());
        assert_eq!(path(".gitignore").extension(), None);
        assert!(file.is_within(&path("src")));
        assert!(file.is_within(&ProjectPath::root()));
        assert!(!path("srcs/a.ts").is_within(&path("src")));
    }

    #[test]
    fn a_position_counts_from_one() {
        assert_eq!(Position::new(0, 1), None);
        assert_eq!(Position::new(1, 0), None);
        assert_eq!(Position::from_zero(0, 0), Position::START);
        assert_eq!(Position::from_zero(2, 4).to_string(), "3:5");
    }
}
