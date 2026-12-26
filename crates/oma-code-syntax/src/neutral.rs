//! Forms that are valid and that a parser does not know. They are made neutral, and then the text is read once more.

use std::iter;
use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::{Regex, RegexBuilder};

/// What stands in the place of a form: this text, and its last sign as often as it takes to make it as long as the form.
pub(crate) type Instead = &'static str;

/// The words with which a declaration begins that can lie inside of something else.
static DECLARES: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"\b(?:class|const|def|function|let|using|var)\b"));

/// The first group of each pattern is replaced. Each of these groups has as many opening as closing brackets and quotes.
pub(crate) struct Forms(Vec<(Regex, Instead)>);

impl Forms {
    pub fn new(forms: &[(impl AsRef<str>, Instead)]) -> Self {
        let forms = forms.iter();
        let forms = forms.map(|(pattern, instead)| (compiled(pattern.as_ref()), *instead));
        Self(forms.collect())
    }

    /// The text with these forms made neutral, one after the other. All places in it are those of the text itself.
    pub fn neutral(&self, text: &str) -> String {
        let mut other = text.as_bytes().to_vec();
        for (pattern, instead) in &self.0 {
            let found = pattern.captures_iter(&other);
            let found = found.map(|one| one.get(1).expect("every pattern has one group").range());
            for range in found.collect::<Vec<_>>() {
                if !can_declare(&other[range.clone()]) {
                    replace(&mut other[range], instead);
                }
            }
        }
        // They begin and end between characters.
        String::from_utf8(other).unwrap_or_else(|_| text.to_owned())
    }
}

/// Blanks and the ends of words are those of ASCII, which needs no tables.
pub(crate) fn compiled(pattern: &str) -> Regex {
    let pattern = RegexBuilder::new(pattern).unicode(false).build();
    pattern.expect("a test uses every pattern")
}

/// Something with a declaration in it stays what it is: else nobody would say that it is missing.
pub(crate) fn can_declare(text: &[u8]) -> bool {
    DECLARES.is_match(text)
}

/// Puts blanks there.
pub(crate) fn blank(text: &mut String, range: Range<usize>) {
    let signs = text[range.clone()].bytes();
    let blanks = signs.map(|sign| if is_end(sign) { sign.into() } else { ' ' });
    let blanks: String = blanks.collect();
    text.replace_range(range, &blanks);
}

/// The ends of lines stay where they are.
fn is_end(sign: u8) -> bool {
    matches!(sign, b'\n' | b'\r')
}

fn replace(bytes: &mut [u8], instead: Instead) {
    let last = instead.bytes().last().expect("none of them is empty");
    let instead = instead.bytes().chain(iter::repeat(last));
    for (byte, other) in bytes.iter_mut().zip(instead) {
        if !is_end(*byte) {
            *byte = other;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_neutral_text_has_the_same_places() {
        let forms = Forms::new(&[(r"<([^>]*)>", "x ")]);
        let text = "a<한:\r\n b>\n c<>";
        assert_eq!(forms.neutral(text), "a<x   \r\n  >\n c<>");
        let mut changed = text.to_owned();
        blank(&mut changed, 2..10);
        assert_eq!(changed, "a<    \r\n  >\n c<>");
    }

    #[test]
    fn nothing_that_can_declare_something_is_replaced() {
        let forms = Forms::new(&[(r"<([^>]*)>", " ")]);
        for (text, other) in [
            ("a<b> c<let d>", "a< > c<let d>"),
            ("a<letter>", "a<      >"),
            ("nothing", "nothing"),
        ] {
            assert_eq!(forms.neutral(text), other);
        }
    }

    /// What one has made neutral is nothing that the next one can find.
    #[test]
    fn one_form_inside_of_another() {
        let forms = Forms::new(&[(r"<([^>]*)>", " "), (r"(b)", "x")]);
        assert_eq!(forms.neutral("a<b> b"), "a< > x");
    }
}
