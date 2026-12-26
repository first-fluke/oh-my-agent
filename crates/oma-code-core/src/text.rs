//! A file as text, and the ways in which programs count places in it.

use std::fmt;
use std::ops::{Deref, Range};
use std::sync::{Arc, OnceLock};

use serde::{Serialize, Serializer};

use crate::{Position, Span};

/// How many bytes lie between two notes of [`Counts`].
const STEP: usize = 512;

/// The text of a file as it was read once for a question. Every part of the question works with this
/// text, so an edit in the meantime cannot move a place.
///
/// Offsets are bytes of the text, a byte order mark at its beginning not counted. An offset behind the
/// end means the end, and one inside a character means the beginning of that character.
///
/// A `\r` that no `\n` follows is a `\n` here. In all languages it ends a line, and a comment with it, so
/// nobody else has to know this. No offset changes.
#[derive(Debug)]
pub struct SourceText {
    text: String,
    exact: bool,
    /// Where each line begins.
    lines: OnceLock<Vec<u32>>,
    /// Characters and UTF-16 units in front of every `STEP`th byte; empty when each byte is a character.
    counts: OnceLock<Vec<Counts>>,
}

/// A line of a text, without its end. It is no copy: in a built file a line can be as long as the whole file, and an
/// answer can have hundreds of places in it.
#[derive(Clone)]
pub struct Line {
    text: Arc<SourceText>,
    place: Range<usize>,
}

impl Line {
    /// Nothing when the text has no such line. `line` counts from 1.
    pub fn new(text: Arc<SourceText>, line: u32) -> Option<Self> {
        let place = text.line_range(line)?;
        Some(Self { text, place })
    }
}

impl Deref for Line {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text.as_str()[self.place.clone()]
    }
}

/// A text with only this line.
impl From<&str> for Line {
    fn from(line: &str) -> Self {
        Self {
            text: Arc::new(SourceText::new(line)),
            place: 0..line.len(),
        }
    }
}

impl Default for Line {
    fn default() -> Self {
        "".into()
    }
}

impl PartialEq for Line {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl Eq for Line {}

impl fmt::Debug for Line {
    fn fmt(&self, form: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, form)
    }
}

impl Serialize for Line {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Counts {
    characters: u32,
    units: u32,
}

impl Counts {
    fn add(&mut self, bytes: &[u8]) {
        for byte in bytes {
            // A character begins at every byte that does not continue one; four bytes are two units.
            self.characters += u32::from(byte & 0xC0 != 0x80);
            self.units += u32::from(byte & 0xC0 != 0x80) + u32::from(*byte >= 0xF0);
        }
    }
}

impl SourceText {
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        Self::whole(with_ended_lines(&text).unwrap_or(text), true)
    }

    /// Reads UTF-8, and UTF-16 when a byte order mark says so. Bytes that are neither become `U+FFFD`,
    /// and [`is_exact`](Self::is_exact) tells that this has happened.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let (text, exact) = decoded(bytes);
        Self::whole(with_ended_lines(&text).unwrap_or(text), exact)
    }

    /// The same, but each `\r` stays as it is, for somebody who looks for one.
    pub(crate) fn as_on_disk(bytes: Vec<u8>) -> Self {
        let (text, exact) = decoded(bytes);
        Self::whole(text, exact)
    }

    fn whole(text: String, exact: bool) -> Self {
        Self {
            text,
            exact,
            lines: OnceLock::new(),
            counts: OnceLock::new(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Gives its memory to the next text.
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.text.into_bytes()
    }

    /// Gives back what it does not need of memory that was there before.
    pub(crate) fn shrink(&mut self) {
        // It has room for one byte more, see `read_all`.
        self.text.shrink_to(self.text.len() + 1);
    }

    /// Was every byte of the file readable as text? If not, names that are not ASCII can be missing here.
    pub fn is_exact(&self) -> bool {
        self.exact
    }

    fn starts(&self) -> &[u32] {
        self.lines.get_or_init(|| {
            let bytes = self.text.as_bytes();
            let ends = bytes.iter().enumerate().filter(|&(at, byte)| {
                // As language servers count: `\n`, `\r\n` and a `\r` alone end a line.
                *byte == b'\n' || (*byte == b'\r' && bytes.get(at + 1) != Some(&b'\n'))
            });
            std::iter::once(0)
                .chain(ends.map(|(at, _)| small(at + 1)))
                .collect()
        })
    }

    fn marks(&self) -> &[Counts] {
        self.counts.get_or_init(|| {
            if self.text.is_ascii() {
                return Vec::new();
            }
            let mut now = Counts::default();
            self.text
                .as_bytes()
                .chunks(STEP)
                .map(|chunk| {
                    let before = now;
                    now.add(chunk);
                    before
                })
                .collect()
        })
    }

    /// Characters and units in front of a byte.
    fn count(&self, offset: usize) -> Counts {
        let marks = self.marks();
        let Some(last) = marks.len().checked_sub(1) else {
            return Counts {
                characters: small(offset),
                units: small(offset),
            };
        };
        let mark = (offset / STEP).min(last);
        let mut counts = marks[mark];
        counts.add(&self.text.as_bytes()[mark * STEP..offset]);
        counts
    }

    /// Walks to the first character that has `goal` in front of it.
    fn seek(&self, goal: u32, of: fn(Counts) -> u32, width: fn(char) -> usize) -> usize {
        let marks = self.marks();
        if marks.is_empty() {
            return self.text.floor_char_boundary(goal as usize);
        }
        let mark = marks.partition_point(|counts| of(*counts) <= goal) - 1;
        let mut offset = self.text.ceil_char_boundary(mark * STEP);
        let mut before = of(marks[mark]);
        for character in self.text[offset..].chars() {
            let next = before + small(width(character));
            if next > goal {
                break;
            }
            offset += character.len_utf8();
            before = next;
        }
        offset
    }

    /// How many lines the text has. An empty text has one, and so has the end behind a last line break.
    pub fn line_count(&self) -> u32 {
        small(self.starts().len())
    }

    /// A line without its end; `line` counts from 1.
    pub fn line(&self, line: u32) -> Option<&str> {
        self.line_range(line).map(|range| &self.text[range])
    }

    /// Where a line stands, as offsets, without its end.
    pub fn line_range(&self, line: u32) -> Option<Range<usize>> {
        let starts = self.starts();
        let index = line.checked_sub(1)? as usize;
        let from = *starts.get(index)? as usize;
        let to = starts
            .get(index + 1)
            .map_or(self.text.len(), |next| *next as usize);
        let line = self.text[from..to].trim_end_matches(['\n', '\r']);
        Some(from..from + line.len())
    }

    /// The place of an offset.
    pub fn position(&self, offset: usize) -> Position {
        let offset = self.text.floor_char_boundary(offset);
        let starts = self.starts();
        let row = starts.partition_point(|start| *start as usize <= offset) - 1;
        let column = self.count(offset).characters - self.count(starts[row] as usize).characters;
        Position::from_zero(small(row), column)
    }

    /// The places of a stretch.
    pub fn span(&self, from: usize, to: usize) -> Span {
        Span {
            from: self.position(from),
            to: self.position(to),
        }
    }

    /// The offset of a place. Nothing when the text has no such line, or when the line is shorter; the
    /// place behind the last character of a line exists.
    pub fn offset(&self, at: Position) -> Option<usize> {
        let line = self.line(at.line())?;
        let start = self.starts()[at.line() as usize - 1] as usize;
        let before = at.column() as usize - 1;
        if self.marks().is_empty() {
            return (before <= line.len()).then_some(start + before);
        }
        line.char_indices()
            .map(|(offset, _)| offset)
            .chain([line.len()])
            .nth(before)
            .map(|offset| start + offset)
    }

    /// How many UTF-16 units stand in front of an offset, as TypeScript and Dart count in a file.
    pub fn to_utf16(&self, offset: usize) -> u32 {
        self.count(self.text.floor_char_boundary(offset)).units
    }

    /// The offset behind so many UTF-16 units.
    pub fn from_utf16(&self, units: u32) -> usize {
        self.seek(units, |counts| counts.units, char::len_utf16)
    }

    /// Row and UTF-16 units in it, both from 0, as language servers count when nothing else is agreed on.
    pub fn to_lsp(&self, offset: usize) -> (u32, u32) {
        let offset = self.text.floor_char_boundary(offset);
        let starts = self.starts();
        let row = starts.partition_point(|start| *start as usize <= offset) - 1;
        let units = self.count(offset).units - self.count(starts[row] as usize).units;
        (small(row), units)
    }

    /// The offset that a language server means. As its protocol asks, a place behind the end of a line is
    /// the end of that line. Nothing when the text has no such line.
    pub fn from_lsp(&self, row: u32, units: u32) -> Option<usize> {
        let line = self.line(row.checked_add(1)?)?;
        let start = self.starts()[row as usize] as usize;
        let before = self.count(start).units;
        Some(
            self.from_utf16(before.saturating_add(units))
                .min(start + line.len()),
        )
    }
}

/// The text in these bytes, and whether each of them could be read as text.
fn decoded(bytes: Vec<u8>) -> (String, bool) {
    let units = |wide: &[u8], unit: fn([u8; 2]) -> u16| -> Vec<u16> {
        let (pairs, _) = wide.as_chunks::<2>();
        pairs.iter().map(|pair| unit(*pair)).collect()
    };
    let wide = match bytes.as_slice() {
        [0xFF, 0xFE, rest @ ..] => Some((units(rest, u16::from_le_bytes), rest.len())),
        [0xFE, 0xFF, rest @ ..] => Some((units(rest, u16::from_be_bytes), rest.len())),
        _ => None,
    };
    if let Some((units, length)) = wide {
        let text = String::from_utf16(&units);
        let exact = text.is_ok() && length % 2 == 0;
        let text = text.unwrap_or_else(|_| String::from_utf16_lossy(&units));
        return (text, exact);
    }
    let bytes = match bytes.strip_prefix(b"\xEF\xBB\xBF") {
        Some(rest) => rest.to_vec(),
        None => bytes,
    };
    match String::from_utf8(bytes) {
        Ok(text) => (text, true),
        Err(error) => (
            String::from_utf8_lossy(error.as_bytes()).into_owned(),
            false,
        ),
    }
}

/// The text with a `\n` for each `\r` that no `\n` follows. Nothing when it has none, as nearly all texts.
fn with_ended_lines(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let first = memchr::memchr(b'\r', bytes)?;
    // Without a way out of this loop the processor looks at many bytes at once. So `\r\n` costs nothing either.
    let has_one = |found, two: &[u8]| found | ((two[0] == b'\r') & (two[1] != b'\n'));
    if !bytes[first..].windows(2).fold(false, has_one) && !text.ends_with('\r') {
        return None;
    }
    let mut bytes = bytes.to_vec();
    for at in first..bytes.len() {
        if bytes[at] == b'\r' && bytes.get(at + 1) != Some(&b'\n') {
            bytes[at] = b'\n';
        }
    }
    // It is still UTF-8.
    String::from_utf8(bytes).ok()
}

/// Files are far smaller than 4 GiB: [`Context::read`](crate::Context::read) refuses larger ones.
fn small(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(line: u32, column: u32) -> Position {
        Position::new(line, column).unwrap()
    }

    #[test]
    fn lines_end_as_in_an_editor() {
        let text = SourceText::new("a\r\nbc\n\rd\r");
        assert_eq!(text.line_count(), 5);
        let lines: Vec<_> = (0..=6).map(|line| text.line(line)).collect();
        assert_eq!(
            lines,
            [
                None,
                Some("a"),
                Some("bc"),
                Some(""),
                Some("d"),
                Some(""),
                None
            ]
        );
        assert_eq!(SourceText::new("").line_count(), 1);
    }

    #[test]
    fn a_carriage_return_alone_ends_a_line() {
        for (written, expected) in [
            ("a\r\nb\n", "a\r\nb\n"),
            ("// é\rb\r", "// é\nb\n"),
            ("\r\r\n\n\r\r", "\n\r\n\n\n\n"),
        ] {
            assert_eq!(SourceText::new(written).as_str(), expected);
            let bytes = written.as_bytes().to_vec();
            assert_eq!(SourceText::from_bytes(bytes.clone()).as_str(), expected);
            let on_disk = SourceText::as_on_disk(bytes);
            assert_eq!(on_disk.as_str(), written);
            assert_eq!(on_disk.starts(), SourceText::new(written).starts());
        }
        let wide = SourceText::from_bytes(b"\xFF\xFEa\0\r\0".to_vec());
        assert_eq!((wide.as_str(), wide.is_exact()), ("a\n", true));
        let korean = SourceText::from_bytes(b"\xC7\ra".to_vec());
        assert_eq!((korean.as_str(), korean.is_exact()), ("\u{FFFD}\na", false));
    }

    #[test]
    fn a_column_is_a_character() {
        // 한 has three bytes and one unit, the rocket four bytes and two units.
        let text = SourceText::new("let 한 = \"🚀\"; x\n\ty");
        let x = text.as_str().find('x').unwrap();
        assert_eq!(text.position(x), at(1, 14));
        assert_eq!(text.offset(at(1, 14)), Some(x));
        assert_eq!(text.to_lsp(x), (0, 14));
        assert_eq!(text.from_lsp(0, 14), Some(x));
        assert_eq!(text.to_utf16(x), 14);
        assert_eq!(text.from_utf16(14), x);
        let y = text.as_str().find('y').unwrap();
        assert_eq!(text.position(y), at(2, 2));
        assert_eq!(text.to_lsp(y), (1, 1));
    }

    #[test]
    fn places_that_do_not_exist() {
        let text = SourceText::new("ab\ncd");
        assert_eq!(text.offset(at(1, 3)), Some(2), "behind the last character");
        assert_eq!(text.offset(at(1, 4)), None);
        assert_eq!(text.offset(at(3, 1)), None);
        assert_eq!(
            text.from_lsp(0, 99),
            Some(2),
            "the protocol says: the end of the line"
        );
        assert_eq!(text.from_lsp(2, 0), None);
        assert_eq!(text.from_utf16(99), 5);
        assert_eq!(text.position(99), at(2, 3));
        let wide = SourceText::new("é🚀");
        assert_eq!(wide.offset(at(1, 3)), Some(6));
        assert_eq!(wide.offset(at(1, 4)), None);
        assert_eq!(wide.from_utf16(2), 2, "between the halves of the rocket");
        assert_eq!(wide.position(3), at(1, 2), "inside of the rocket");
    }

    /// Long lines and characters on the border of two notes: every place is translated there and back.
    #[test]
    fn every_place_comes_back() {
        for sign in ["x", "é", "한", "🚀", "a🚀é"] {
            for shift in 0..4 {
                let text = SourceText::new("-".repeat(shift) + &sign.repeat(700) + "\n" + sign);
                let (mut units, mut last) = (0, Position::START);
                for (offset, character) in text.as_str().char_indices() {
                    let place = text.position(offset);
                    assert!(offset == 0 || place > last);
                    last = place;
                    assert_eq!(text.offset(place), Some(offset));
                    assert_eq!(text.to_utf16(offset), units);
                    assert_eq!(text.from_utf16(units), offset);
                    let (row, unit) = text.to_lsp(offset);
                    assert_eq!(text.from_lsp(row, unit), Some(offset));
                    units += u32::try_from(character.len_utf16()).unwrap();
                }
            }
        }
    }

    #[test]
    fn a_file_in_another_encoding() {
        let mark = SourceText::from_bytes(b"\xEF\xBB\xBFab".to_vec());
        assert_eq!((mark.as_str(), mark.is_exact()), ("ab", true));
        let little = SourceText::from_bytes(b"\xFF\xFEa\0\xD5\xD5".to_vec());
        assert_eq!((little.as_str(), little.is_exact()), ("a헕", true));
        let big = SourceText::from_bytes(b"\xFE\xFF\0a\0".to_vec());
        assert_eq!((big.as_str(), big.is_exact()), ("a", false));
        // "한" in CP949: the names in ASCII beside it are still there.
        let korean = SourceText::from_bytes(b"total // \xC7\xD1".to_vec());
        assert!(korean.as_str().starts_with("total // "));
        assert!(!korean.is_exact());
    }
}
