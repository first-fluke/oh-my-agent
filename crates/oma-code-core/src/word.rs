//! Names in a text, without a parser.

use memchr::memmem::Finder;

use crate::Language;

/// A name to look for. It counts where it stands between characters that cannot belong to a name.
///
/// This finds every use that is written with this name, and more: the same name for something else, and
/// in comments and texts. What each place means is for the engine to say.
#[derive(Debug)]
pub struct Word<'a> {
    finder: Finder<'a>,
    language: Language,
    /// Does the name begin and end with a character of names? One like `#total` or `a-b` need not.
    begins: bool,
    ends: bool,
}

impl<'a> Word<'a> {
    pub fn new(name: &'a str, language: Language) -> Self {
        let in_name = |character: Option<char>| character.is_some_and(|c| belongs(c, language));
        Self {
            finder: Finder::new(name),
            language,
            begins: in_name(name.chars().next()),
            ends: in_name(name.chars().next_back()),
        }
    }

    /// Where the name stands in a text, as offsets.
    pub fn places<'t>(&'t self, text: &'t str) -> impl Iterator<Item = usize> + 't {
        let in_name = |character: Option<char>| {
            character.is_some_and(|character| belongs(character, self.language))
        };
        let length = self.finder.needle().len();
        let found = self.finder.find_iter(text.as_bytes());
        found.filter(move |at| {
            length > 0
                && !(self.begins && in_name(text[..*at].chars().next_back()))
                && !(self.ends && in_name(text[at + length..].chars().next()))
        })
    }

    pub fn is_in(&self, text: &str) -> bool {
        self.places(text).next().is_some()
    }
}

/// `$` belongs to names in TypeScript only. In Dart it stands in front of one inside of a text.
fn belongs(character: char, language: Language) -> bool {
    character.is_alphanumeric()
        || character == '_'
        || (character == '$' && language == Language::TypeScript)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(text: &str, name: &str, language: Language) -> Vec<usize> {
        Word::new(name, language).places(text).collect()
    }

    #[test]
    fn a_name_stands_by_itself() {
        let text = "total subtotal total_ total2 a.total(total)";
        assert_eq!(places(text, "total", Language::Python), [0, 31, 37]);
        assert!(places("", "total", Language::Python).is_empty());
        assert!(places("total", "", Language::Python).is_empty());
    }

    #[test]
    fn a_dollar_belongs_to_names_in_typescript() {
        assert_eq!(places("$a a$ a", "a", Language::TypeScript), [6]);
        assert_eq!(places("$a", "$a", Language::TypeScript), [0]);
        assert_eq!(places("'$a and ${a}'", "a", Language::Dart), [2, 10]);
    }

    #[test]
    fn letters_of_every_script_belong_to_names() {
        assert_eq!(
            places("größe größe_ übergröße", "größe", Language::Python),
            [0]
        );
        assert_eq!(places("名前 = 1; 名 = 2", "名", Language::Python), [12]);
        assert_eq!(
            places("«total»\u{a0}total…", "total", Language::Dart),
            [2, 11]
        );
    }

    #[test]
    fn a_name_can_begin_with_a_sign() {
        assert_eq!(places("this.#a = #ab", "#a", Language::TypeScript), [5]);
        assert_eq!(places("x['a-b']", "a-b", Language::TypeScript), [3]);
    }
}
