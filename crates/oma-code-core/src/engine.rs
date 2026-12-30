//! What the crate of a language fills.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::mem;
use std::sync::Arc;

use serde::Serialize;

use crate::{
    Answer, Context, Declaration, Diagnostic, EngineStatus, Found, Limits, Open, Operation, Place,
    ProjectPath, Reason, Refusal, SourceText, Symbol, Use, Why,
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

    /// Is this a file of this language? For all files of a project that takes less time than to ask for the language of each.
    pub fn has(self, path: &ProjectPath) -> bool {
        let extension = path.extension();
        extension.is_some_and(|extension| self.extensions().contains(&extension))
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

    /// What the compiler says about files. It gets one look after the other, because what it says about one can decide
    /// what else is worth a look: `next` hears about each of them and gives the one after it.
    ///
    /// These are files of [`Language::checking`]. One that the compiler said nothing about, and that is not
    /// proven to be without a problem, is named as [`Open`](crate::Open): with its look, or at the end when it concerns
    /// all of them.
    ///
    /// # Errors
    /// There is no answer at all.
    fn diagnostics(&self, context: &Context, first: Look, next: &mut Next<'_>) -> Answer<()>;

    /// The files in which something can be wrong because these have changed, those with the fewest imports in between first.
    /// The changed ones are not among them, and neither is a file that sees nothing of what is different: after an edit
    /// inside of a body there are none.
    ///
    /// This decides what the compiler looks at, so it has to cost much less than the compiler does. Where nobody can say
    /// which files use a changed one, that is named as [`Open`](crate::Open).
    ///
    /// # Errors
    /// The question is over.
    fn dependents(&self, context: &Context, changes: &[Change]) -> Answer<Vec<ProjectPath>> {
        let _ = context;
        let open = changes.iter().map(|change| {
            let message = format!("nobody here knows which files use {}", change.path);
            Open::file(change.path.clone(), Why::Undecided, message)
        });
        Ok(Found::new(Vec::new(), open.collect()))
    }

    /// Can [`dependents`](Self::dependents) work on another thread while the compiler takes its first look at the changed
    /// files, see [`Context::beside`]? For a language in which nobody has measured what both take together it waits.
    fn searches_beside(&self) -> bool {
        false
    }
}

/// A file that was written, or that is gone or new.
#[derive(Debug, Clone)]
pub struct Change {
    pub path: ProjectPath,
    /// What it was before. Of today it is what [`Context::read`] says.
    pub before: Before,
}

/// What a file was before a change.
#[derive(Debug, Clone)]
pub enum Before {
    /// Nobody has said it, so everything in the file counts as changed.
    Unknown,
    /// It was not there.
    Nothing,
    Text(Arc<SourceText>),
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

/// What a compiler looks at in one go.
#[derive(Debug, Clone, Default)]
pub struct Look {
    /// Each of them once.
    pub files: Vec<ProjectPath>,
    /// From this look on these count in place of the texts on the disk, and for every file. One change can go over several
    /// files, and the earlier text of one means something only beside those of the others. A file with none is not there.
    /// Where a compiler cannot be told that, it is empty.
    pub texts: BTreeMap<ProjectPath, Option<Arc<SourceText>>>,
    /// Somebody compares this look with another one. So what the compiler says must not depend on which of its threads is
    /// the fastest.
    pub is_compared: bool,
}

impl Look {
    /// Its texts for a compiler that cannot be told that a file is not there.
    pub fn take_texts(&mut self) -> BTreeMap<ProjectPath, Arc<SourceText>> {
        let texts = mem::take(&mut self.texts).into_iter();
        let texts = texts.map(|(path, text)| {
            let text = text.unwrap_or_else(|| Arc::new(SourceText::new("")));
            (path, text)
        });
        texts.collect()
    }
}

/// Hears what the compiler says about each file of a look, in their order, and gives the next look. With none it was the
/// last.
pub type Next<'n> = dyn FnMut(Found<Vec<Checked>>) -> Result<Option<Look>, Refusal> + Send + 'n;

/// What a compiler says about one file.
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
