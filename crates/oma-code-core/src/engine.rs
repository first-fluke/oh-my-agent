//! What the crate of a language fills.

use std::collections::HashSet;
use std::fmt;

use serde::Serialize;

use crate::{
    Answer, Context, Declaration, Diagnostic, EngineStatus, Found, Limits, Open, Operation, Place,
    ProjectPath, Reason, Refusal, Symbol, Use,
};

/// A language whose types somebody here understands. Text search and names of files work for all files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// JavaScript, too.
    TypeScript,
    Python,
    Dart,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::TypeScript, Self::Python, Self::Dart];

    /// The language of a file, by its ending.
    pub fn of(path: &ProjectPath) -> Option<Self> {
        let extension = path.extension()?;
        Self::ALL
            .into_iter()
            .find(|language| language.extensions().contains(&extension))
    }

    /// The language whose compiler checks a file. These are its sources, and for Dart the two files beside
    /// them that set up a package. For all other questions those two are no Dart.
    pub fn checking(path: &ProjectPath) -> Option<Self> {
        match path.name() {
            "pubspec.yaml" | "analysis_options.yaml" => Some(Self::Dart),
            _ => Self::of(path),
        }
    }

    /// The endings of its files, without the dot.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::TypeScript => &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"],
            Self::Python => &["py", "pyi"],
            Self::Dart => &["dart"],
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TypeScript => "TypeScript",
            Self::Python => "Python",
            Self::Dart => "Dart",
        })
    }
}

/// Answers for one language what needs its types.
///
/// The rules for every answer:
///
/// - Each place where the text has the name is in the answer, or proven to mean something else, or named
///   as [`Open`](crate::Open). Nothing is left out in silence, and an empty answer is proven the same way.
/// - Files are read through [`Context::read`] only, so all steps of a question see the same text. After a
///   program that reads the disk itself, [`Context::changed`] tells which files are open for this reason.
/// - Programs are started through [`Context::start`] only, so they end with the question.
/// - Long work of its own calls [`Context::check`] now and then.
/// - Nothing is kept between questions, and nothing is written into the project.
pub trait Engine: Sync {
    fn language(&self) -> Language;

    /// What `status` tells about the program behind this engine. Nothing is started for it.
    fn status(&self, context: &Context) -> EngineStatus;

    /// How much an operation may use before it is refused.
    fn limits(&self, operation: Operation) -> Limits {
        let _ = operation;
        Limits::default()
    }

    /// Every place that means `symbol`, in all files of the project that Git does not ignore. The
    /// declaration itself is not listed.
    ///
    /// # Errors
    /// There is no answer at all, not even an incomplete one.
    fn references(&self, context: &Context, symbol: &Symbol) -> Answer<Vec<Use>>;

    /// The same for all that one name stands for at once: every place that means at least one of these symbols.
    ///
    /// # Errors
    /// There is no answer for one of them.
    fn references_of_all(&self, context: &Context, symbols: &[Symbol]) -> Answer<Vec<Use>> {
        let mut all = Found::new(Vec::new(), Vec::new());
        for symbol in symbols {
            all = all.join(self.references(context, symbol)?);
        }
        Ok(all.settled())
    }

    /// Does [`references_of_files`](Self::references_of_files) answer for this language?
    fn lists_uses_of_files(&self) -> bool {
        false
    }

    /// Every place that means one of these files as a whole: each import that names it, and each use of a name that stands
    /// for it, like `cart` in Python's `cart.total` behind `from shop import cart`. Who takes something out of a file names
    /// it, too, so every file that imports one of these has at least one place here. That holds as well for a file that is
    /// gone by now.
    ///
    /// # Errors
    /// There is no answer at all, not even an incomplete one. It is [`Unsupported`](Reason::Unsupported) as long as nobody
    /// does this for the language.
    fn references_of_files(&self, context: &Context, files: &[ProjectPath]) -> Answer<Vec<Use>> {
        let _ = (context, files);
        let message = format!("nobody lists the uses of files in {}", self.language());
        Err(Refusal::new(Reason::Unsupported, message))
    }

    /// Where the name at each place is declared, in the order of the places: never an import on the way,
    /// unless it leads nowhere. A declaration can have several places, like overloads.
    ///
    /// A name stands at each of these places. One that cannot be decided has no declaration here and is
    /// named as [`Open`](crate::Open).
    ///
    /// # Errors
    /// There is no answer for any of them.
    fn definition(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>>;

    /// Does one of the names at these places mean this whole file, like `cart` in Python's `import cart`, and none of
    /// them what stands first in it? Both are declared at the begin of the file.
    ///
    /// # Errors
    /// There is no answer.
    fn means_file(
        &self,
        context: &Context,
        places: &[Place],
        file: &ProjectPath,
    ) -> Result<bool, Refusal> {
        let _ = (context, places, file);
        Ok(false)
    }

    /// What a question about the uses of the name at each place is about, in the same form. For most names this is
    /// what [`definition`](Self::definition) says. But `{ total }` in a pattern of TypeScript names a property and
    /// declares a variable, and who asks there means both.
    ///
    /// # Errors
    /// There is no answer for any of them.
    fn meanings(&self, context: &Context, places: &[Place]) -> Answer<Vec<Vec<Declaration>>> {
        self.definition(context, places)
    }

    /// What the compiler says about each text, in the same order. All of them are asked in one go.
    ///
    /// These are files of [`Language::checking`]. One that the compiler said nothing about, and that is not
    /// proven to be without a problem, is named as [`Open`](crate::Open).
    ///
    /// # Errors
    /// There is no answer at all.
    fn diagnostics(&self, context: &Context, texts: &[TextToCheck]) -> Answer<Vec<Checked>>;
}

impl Found<Vec<Use>> {
    /// The uses of several things together: what is a use of one of them is in no doubt because of the others.
    pub fn settled(self) -> Self {
        match self {
            Self::Incomplete(some) => {
                let uses = some.items().iter();
                let uses: HashSet<_> = uses.map(|one| (&one.place.path, one.place.at)).collect();
                let is_open =
                    |open: &&Open| open.at.is_none_or(|at| !uses.contains(&(&open.path, at)));
                let open = some.open().iter().filter(is_open).cloned().collect();
                Self::new(some.into_items(), open)
            }
            complete => complete,
        }
    }
}

/// A file that a compiler is asked about.
///
/// The same file can come twice, as it is now and as it was before: the caller compares the two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextToCheck {
    pub path: ProjectPath,
    /// This text in place of the one on disk. All entries with a text belong together: each is checked beside
    /// the texts of the others, because one change can go over several files. An entry without one is
    /// checked as if the others were not there. Everything else counts as it is on disk.
    pub text: Option<String>,
}

impl TextToCheck {
    /// In which order these texts are looked at, by their numbers. First the files as they are on disk, then all
    /// other texts together: when a change goes over several files, the earlier text of one means something only
    /// beside those of the others. One more text for the same file has to wait for the next round.
    #[must_use]
    pub fn rounds(texts: &[Self], numbers: Vec<usize>) -> Vec<Vec<usize>> {
        let (now, mut others): (Vec<_>, Vec<_>) = numbers
            .into_iter()
            .partition(|number| texts[*number].text.is_none());
        let mut rounds = vec![now];
        while !others.is_empty() {
            let mut seen = HashSet::new();
            let (round, later) = others
                .into_iter()
                .partition(|number| seen.insert(&texts[*number].path));
            rounds.push(round);
            others = later;
        }
        rounds
    }
}

/// What a compiler says about one text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checked {
    /// Everything that it found. With an empty list the text was looked at and has no problem.
    Analysed(Vec<Diagnostic>),
    /// The settings of the project leave this file out, so nobody looked at it.
    Excluded,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_of_texts() {
        let texts = [("a", 0), ("a", 1), ("b", 0), ("a", 2), ("b", 1), ("c", 0)];
        let texts = texts.map(|(path, number)| TextToCheck {
            path: ProjectPath::new(path).unwrap(),
            text: (number > 0).then(|| number.to_string()),
        });
        let rounds = |numbers| TextToCheck::rounds(&texts, numbers);
        assert_eq!(
            rounds((0..6).collect()),
            [vec![0, 2, 5], vec![1, 4], vec![3]]
        );
        assert_eq!(rounds(vec![0]), [[0]]);
        assert_eq!(rounds(vec![4, 3]), [vec![], vec![4, 3]]);
    }

    #[test]
    fn the_compiler_that_checks_a_file() {
        let checking = |path| Language::checking(&ProjectPath::new(path).unwrap());
        assert_eq!(checking("packages/a/pubspec.yaml"), Some(Language::Dart));
        assert_eq!(checking("analysis_options.yaml"), Some(Language::Dart));
        assert_eq!(checking("lib/a.dart"), Some(Language::Dart));
        assert_eq!(checking("a.ts"), Some(Language::TypeScript));
        assert_eq!(checking("pnpm-lock.yaml"), None);
        let settings = ProjectPath::new("pubspec.yaml").unwrap();
        assert_eq!(Language::of(&settings), None);
    }

    #[test]
    fn the_language_of_a_file() {
        let language = |path| Language::of(&ProjectPath::new(path).unwrap());
        assert_eq!(language("a/b.d.mts"), Some(Language::TypeScript));
        assert_eq!(language("a.jsx"), Some(Language::TypeScript));
        assert_eq!(language("a.pyi"), Some(Language::Python));
        assert_eq!(language("lib/a.dart"), Some(Language::Dart));
        assert_eq!(language("ts"), None);
        assert_eq!(language("a.rs"), None);
    }
}
