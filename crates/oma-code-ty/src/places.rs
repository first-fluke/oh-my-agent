//! What stands at a place, and where it comes from.

use ruff_db::files::{File, FilePath, system_path_to_file};
use ruff_db::panic::catch_unwind;
use ruff_db::source::source_text;
use ruff_text_size::{TextRange, TextSize};
use ty_ide::{
    NavigationTargets, RangedValue, find_references, goto_declaration, goto_definition,
    goto_type_definition, type_hierarchy_supertypes,
};
use ty_project::{ProjectDatabase, SemanticDb as _};
use ty_python_core::ProgramFile;

use crate::messages::{self, About, Found, Looked, Said};

/// So many places of a file go to a thread at a time.
const TOGETHER: usize = 64;

/// Some places of one file.
pub struct Part<'l> {
    file: &'l str,
    places: &'l [u32],
}

/// What is known about the places of a part.
type Known = Vec<Said<Vec<(messages::File, u32, u32)>>>;

/// Divides the places among threads. Two threads in different files do not wait for each other.
pub fn parts(places: &[(String, Vec<u32>)]) -> Vec<Part<'_>> {
    let files = places.iter().flat_map(|(file, places)| {
        let parts = places.chunks(TOGETHER);
        parts.map(move |places| Part { file, places })
    });
    files.collect()
}

pub fn look(db: &ProjectDatabase, about: About, part: &Part) -> Known {
    one_by_one(db, part, |file, place| at(db, about, file, place))
}

/// Does this for every place of a part. What fails at one says nothing about the others.
pub fn one_by_one<'db>(
    db: &'db ProjectDatabase,
    part: &Part,
    look: impl Fn(ProgramFile<'db>, TextSize) -> Vec<(File, TextRange)>,
) -> Known {
    let file = system_path_to_file(db, part.file);
    let Ok(file) = file else {
        let missing = || Err(format!("{} is not there any more", part.file));
        return part.places.iter().map(|_| missing()).collect();
    };
    let text = source_text(db, file);
    let found = part.places.iter().map(|place| {
        if !text.is_char_boundary(*place as usize) {
            return Err(format!(
                "{} changed while the question was answered",
                part.file
            ));
        }
        let found = safely(|| look(db.program_file(file), TextSize::new(*place)))?;
        let found = found
            .into_iter()
            .map(|(file, range)| (named(db, file), range.start().into(), range.end().into()));
        Ok(found.collect())
    });
    found.collect()
}

/// One list of files for all answers.
pub fn together(known: Vec<Known>) -> Looked {
    let mut files: Vec<messages::File> = Vec::new();
    let found = known.into_iter().flatten().map(|said| {
        let numbered = said?.into_iter().map(|(file, from, to)| {
            // The last ones come again most of the time.
            let known = files.iter().rposition(|known| *known == file);
            let number = known.unwrap_or_else(|| {
                files.push(file);
                files.len() - 1
            });
            Found(number, from, to)
        });
        Ok(numbered.collect())
    });
    let found = found.collect();
    Looked { files, found }
}

fn at(
    db: &ProjectDatabase,
    about: About,
    file: ProgramFile<'_>,
    place: TextSize,
) -> Vec<(File, TextRange)> {
    let targets = |found: Option<RangedValue<NavigationTargets>>| {
        let targets = found.into_iter().flatten();
        targets
            .map(|target| (target.file(), target.focus_range()))
            .collect()
    };
    match about {
        About::Declaration => targets(goto_declaration(db, file, place)),
        About::Definition => targets(goto_definition(db, file, place)),
        About::Type => targets(goto_type_definition(db, file, place)),
        About::Uses => {
            let uses = find_references(db, file, place, true).into_iter().flatten();
            uses.map(|usage| (usage.file(), usage.range())).collect()
        }
        About::Bases => {
            let bases = type_hierarchy_supertypes(db, file, place).into_iter();
            bases
                .map(|base| (base.file, base.selection_range))
                .collect()
        }
    }
}

/// A mistake of `ty` is an error with the place in its source, and the process goes on.
pub fn safely<T>(work: impl FnOnce() -> T) -> Said<T> {
    catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(|error| {
        let place = error.location.unwrap_or_default();
        format!("has failed at {place}: {}", error.payload)
    })
}

fn named(db: &ProjectDatabase, file: File) -> messages::File {
    match file.path(db) {
        FilePath::System(path) => messages::File::Disk(path.to_string()),
        FilePath::SystemVirtual(path) => messages::File::Disk(path.to_string()),
        // Its text would begin with `vendored://`.
        FilePath::Vendored(path) => messages::File::Types(path.as_str().to_owned()),
    }
}
