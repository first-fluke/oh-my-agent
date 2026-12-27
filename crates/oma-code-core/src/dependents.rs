//! Which files use a changed declaration, for any language.
//!
//! The crate of a language reads a file into a [`Surface`]: what it takes from others, what it shows to them, and how each
//! of its declarations looks from outside. The surface before a change is compared with the one of today, and what differs
//! goes through the imports from file to file. Inside of a file it goes on to every declaration that shows it to others:
//! `makeCart(): Cart` hands on a change of `Cart`.
//!
//! No compiler has a part in this, and after most edits it ends at once: a function has a new body, and nobody else sees
//! it. When in doubt a file counts. One too many costs time, but one too few is an error that nobody names.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::iter::{self, zip};

use crate::{
    Answer, Before, Change, Context, Found, Language, ProjectPath, Reason, Refusal, SourceText,
    Word,
};

/// The name of an export that is the whole file: `export = cart` in TypeScript and `module.exports` in JavaScript. Who
/// imports anything from such a file gets a part of it.
///
/// It has a space, as all names have that no code can use.
pub const OBJECT: &str = "export =";

/// How much of something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Taken {
    All,
    /// Only the parts with these names: `total` of `cart` in `cart.total`.
    Parts(BTreeSet<String>),
}

impl Taken {
    pub fn part(name: &str) -> Self {
        Self::Parts(BTreeSet::from([name.to_owned()]))
    }

    /// Adds more of the same, and says whether anything of it is new.
    fn join(&mut self, more: Self) -> bool {
        match (&mut *self, more) {
            (Self::All, _) => false,
            (Self::Parts(parts), Self::Parts(more)) => {
                let before = parts.len();
                parts.extend(more);
                parts.len() > before
            }
            (own, Self::All) => {
                *own = Self::All;
                true
            }
        }
    }

    fn meets(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Parts(parts), Self::Parts(others)) => !parts.is_disjoint(others),
            _ => true,
        }
    }
}

/// The names that some code uses, and how much of each.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Uses(HashMap<String, Taken>);

impl Uses {
    pub fn add(&mut self, name: &str, taken: Taken) {
        match self.0.get_mut(name) {
            Some(known) => {
                known.join(taken);
            }
            None => {
                self.0.insert(name.to_owned(), taken);
            }
        }
    }

    pub fn join(&mut self, more: Self) {
        for (name, taken) in more.0 {
            match self.0.get_mut(&name) {
                Some(known) => {
                    known.join(taken);
                }
                None => {
                    self.0.insert(name, taken);
                }
            }
        }
    }

    pub fn remove(&mut self, name: &str) {
        self.0.remove(name);
    }

    pub fn get(&self, name: &str) -> Option<&Taken> {
        self.0.get(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Taken)> {
        self.0.iter().map(|(name, taken)| (name.as_str(), taken))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// How a declaration looks to others.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Shape {
    /// All words that count, with a space in front of each. As long as these stay the same, nobody sees a difference.
    pub text: String,
    /// The names in it that are declared elsewhere.
    pub uses: Uses,
    /// The words of each member of a class or a type.
    pub members: BTreeMap<String, String>,
    /// An import that is right for a type can be wrong for a value.
    pub is_value: bool,
    pub is_type: bool,
}

impl Shape {
    /// Several declarations with one name are one thing: the forms of a function, or an interface and what adds to it.
    pub fn join(&mut self, more: Self) {
        self.text += &more.text;
        self.uses.join(more.uses);
        for (name, text) in more.members {
            *self.members.entry(name).or_default() += &text;
        }
        self.is_value |= more.is_value;
        self.is_type |= more.is_type;
    }

    fn is_same_sort(&self, other: &Self) -> bool {
        (self.is_value, self.is_type) == (other.is_value, other.is_type)
    }

    fn has_word(&self, words: &BTreeSet<String>) -> bool {
        self.text.split([' ', '.']).any(|word| words.contains(word))
    }
}

/// What an import brings.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Brings {
    /// `import "./cart"`
    Nothing,
    /// The whole file under this name: `import * as cart from "./cart"`.
    Object(String),
    /// `import { total as sum } from "./cart"`
    One { name: String, here: String },
    /// All names except these enter the local scope, as in an unprefixed Dart import.
    All { but: BTreeSet<String> },
    /// Others get all names from here, too: `export * from "./cart"`.
    Names { but: BTreeSet<String> },
}

/// What a file takes from others, and what it shows to them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Surface {
    /// By import path.
    pub imports: BTreeMap<String, BTreeSet<Brings>>,
    /// The names under which others get something, and what that is called here.
    pub exports: BTreeMap<String, String>,
    pub declared: BTreeMap<String, Shape>,
    /// What it declares for files that do not import it.
    pub everywhere: BTreeMap<String, Shape>,
    /// What its code uses. An import or an export alone is no use.
    pub uses: Uses,
}

impl Surface {
    /// Where the names come from that it imports: the path, and what they are called there.
    fn brought(&self) -> BTreeMap<&str, BTreeSet<(&str, Option<&str>)>> {
        let mut all = BTreeMap::<_, BTreeSet<_>>::new();
        for (path, brings) in &self.imports {
            for one in brings {
                let (here, name) = match one {
                    Brings::Object(here) => (here, None),
                    Brings::One { name, here } => (here, Some(name.as_str())),
                    Brings::Nothing | Brings::All { .. } | Brings::Names { .. } => continue,
                };
                let sources = all.entry(here.as_str()).or_default();
                sources.insert((path.as_str(), name));
            }
        }
        all
    }

    fn wildcards(&self) -> impl Iterator<Item = (&str, &BTreeSet<String>)> {
        self.imports.iter().flat_map(|(path, brings)| {
            brings.iter().filter_map(|one| match one {
                Brings::All { but } => Some((path.as_str(), but)),
                _ => None,
            })
        })
    }

    /// The paths of which it passes on all names, or all but these.
    fn passing(&self) -> impl Iterator<Item = (&str, &BTreeSet<String>)> {
        self.imports.iter().flat_map(|(path, brings)| {
            brings.iter().filter_map(|one| match one {
                Brings::Names { but } => Some((path.as_str(), but)),
                _ => None,
            })
        })
    }

    /// Adds every declaration that shows one of these names to others.
    fn hand_on(&self, names: &mut Names) {
        loop {
            let shows = |shape: &Shape| {
                let mut uses = shape.uses.iter();
                uses.any(|(name, taken)| names.meets(name, taken))
            };
            let new = self.declared.iter().filter(|(name, shape)| {
                let known = names.0.get(*name);
                known.is_none_or(|news| news.of != Taken::All) && shows(shape)
            });
            let new: Vec<_> = new.map(|(name, _)| name.clone()).collect();
            if new.is_empty() {
                return;
            }
            for name in new {
                names.learn(&name, News::ALL);
            }
        }
    }
}

/// What is different about a name.
#[derive(Debug, Clone, PartialEq, Eq)]
struct News {
    /// So much of it.
    of: Taken,
    /// It is new, or gone, or a type that was a value. So an import can be wrong just because it has this name.
    is_moved: bool,
}

impl News {
    const ALL: Self = Self {
        of: Taken::All,
        is_moved: false,
    };
    const MOVED: Self = Self {
        of: Taken::All,
        is_moved: true,
    };

    /// Adds more about the same name, and says whether anything of it is new.
    fn join(&mut self, more: Self) -> bool {
        let is_new = more.is_moved && !self.is_moved;
        self.is_moved |= more.is_moved;
        self.of.join(more.of) || is_new
    }
}

/// Names about which something is different.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Names(BTreeMap<String, News>);

impl Names {
    /// Adds something about a name, and says whether anything of it is new.
    fn learn(&mut self, name: &str, news: News) -> bool {
        match self.0.get_mut(name) {
            Some(known) => known.join(news),
            None => {
                self.0.insert(name.to_owned(), news);
                true
            }
        }
    }

    fn meets(&self, name: &str, taken: &Taken) -> bool {
        self.0.get(name).is_some_and(|news| news.of.meets(taken))
    }
}

/// What is different about a file for others.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Difference {
    /// By the names under which they get it.
    names: Names,
    /// What is different about all the names of which nobody here knows whether they come from this file.
    others: Option<News>,
    /// The file is new, or gone. Every import of it can be wrong.
    is_moved: bool,
    /// The names of what is different for files that do not import this one, and those of the members in question.
    everywhere: BTreeSet<String>,
    /// What stands in code that uses what is different: the members in question, or a name.
    words: BTreeSet<String>,
}

impl Difference {
    /// Compares what a file was with what it is. `None`: it is not there.
    pub fn new(before: Option<&Surface>, now: Option<&Surface>) -> Self {
        let nothing = Surface::default();
        let (old, new) = (before.unwrap_or(&nothing), now.unwrap_or(&nothing));
        let mut all = Self {
            is_moved: before.is_some() != now.is_some(),
            ..Self::default()
        };
        let mut own = Names::default();
        for (name, was, is) in both(&old.declared, &new.declared) {
            if was != is {
                let is_same_sort = zip(was, is).any(|(was, is)| was.is_same_sort(is));
                own.learn(name, if is_same_sort { News::ALL } else { News::MOVED });
                all.words.extend(members(was, is));
            }
        }
        for (name, was, is) in both(&old.brought(), &new.brought()) {
            if was != is {
                own.learn(name, News::ALL);
            }
        }
        if !old.wildcards().eq(new.wildcards()) {
            for shape in new.declared.values() {
                for (name, _) in shape.uses.iter() {
                    own.learn(name, News::ALL);
                }
            }
        }
        new.hand_on(&mut own);
        for (name, was, is) in both(&old.exports, &new.exports) {
            let news = match (was, is) {
                (Some(was), Some(is)) if was == is => own.0.get(is).cloned(),
                (Some(_), Some(_)) => Some(News::ALL),
                _ => Some(News::MOVED),
            };
            if let Some(news) = news {
                all.names.learn(name, news);
                let was = was.and_then(|was| old.declared.get(was));
                let is = is.and_then(|is| new.declared.get(is));
                if members(was, is).is_empty() {
                    all.words.insert(name.clone());
                }
            }
        }
        if !old.passing().eq(new.passing()) {
            all.others = Some(News::MOVED);
        }
        for (name, was, is) in both(&old.everywhere, &new.everywhere) {
            if was != is {
                let members = members(was, is);
                all.words.extend(members.iter().cloned());
                all.everywhere.extend(members);
                all.everywhere.insert(name.clone());
            }
        }
        all
    }

    /// Everything counts in a file of which nobody knows what it was.
    pub fn unknown(now: Option<&Surface>) -> Self {
        let Some(now) = now else {
            return Self {
                others: Some(News::MOVED),
                is_moved: true,
                ..Self::default()
            };
        };
        let names = now.exports.keys().map(|name| (name.clone(), News::ALL));
        Self {
            names: Names(names.collect()),
            others: now.passing().next().map(|_| News::ALL),
            everywhere: now.everywhere.keys().cloned().collect(),
            words: now.exports.keys().cloned().collect(),
            is_moved: false,
        }
    }

    /// Does nobody else see anything of it?
    pub fn is_nothing(&self) -> bool {
        let is_known = self.names.0.is_empty() && self.others.is_none();
        is_known && !self.is_moved && self.everywhere.is_empty()
    }

    /// What is different about something that somebody gets from the file under this name.
    fn about(&self, name: &str) -> Option<News> {
        let object = || self.names.0.get(OBJECT);
        let news = self.names.0.get(name).or_else(object);
        news.or(self.others.as_ref()).cloned()
    }

    /// The same for somebody who has the whole file as an object.
    fn as_object(&self) -> Option<News> {
        if self.others.is_some() || self.names.0.contains_key(OBJECT) {
            return Some(News::ALL);
        }
        let parts: BTreeSet<_> = self.names.0.keys().cloned().collect();
        (!parts.is_empty()).then_some(News {
            of: Taken::Parts(parts),
            is_moved: false,
        })
    }

    /// Adds more about the exports, and gives back what of it is new.
    fn learn(&mut self, more: Self) -> Self {
        let mut new = Self::default();
        for (name, news) in more.names.0 {
            if self.names.learn(&name, news.clone()) {
                new.names.learn(&name, news);
            }
        }
        if let Some(news) = more.others {
            let is_new = match &mut self.others {
                Some(known) => known.join(news.clone()),
                none => {
                    *none = Some(news.clone());
                    true
                }
            };
            new.others = is_new.then_some(news);
        }
        new
    }
}

/// What two maps have under each name.
fn both<'m, K: Ord, V>(
    one: &'m BTreeMap<K, V>,
    other: &'m BTreeMap<K, V>,
) -> impl Iterator<Item = (&'m K, Option<&'m V>, Option<&'m V>)> {
    let names: BTreeSet<_> = one.keys().chain(other.keys()).collect();
    let names = names.into_iter();
    names.map(|name| (name, one.get(name), other.get(name)))
}

/// The members that are different in something that was there before and is there now.
fn members(was: Option<&Shape>, is: Option<&Shape>) -> BTreeSet<String> {
    let (Some(was), Some(is)) = (was, is) else {
        return BTreeSet::new();
    };
    let all = both(&was.members, &is.members);
    let different = all.filter(|(_, was, is)| was != is);
    different.map(|(name, ..)| name.clone()).collect()
}

/// Compare the old texts with the files on disk before doing any project-wide work.
/// Only changes visible outside the file need an import search.
///
/// # Errors
/// The question is over.
pub fn differences(
    context: &Context,
    changes: &[Change],
    read: impl Fn(&ProjectPath, &str) -> Option<Surface>,
) -> Answer<BTreeMap<ProjectPath, Difference>> {
    let mut changed = BTreeMap::new();
    let mut open = Vec::new();
    for Change { path, before } in changes {
        context.check()?;
        let now = match context.read(path) {
            Ok(text) => Some(text),
            Err(unread) if unread.reason == Reason::NoSuchFile => None,
            Err(unread) => {
                open.push(unread.into());
                continue;
            }
        };
        let before = match before {
            Before::Unknown => None,
            Before::Nothing => Some(None),
            Before::Text(text) => Some(Some(text)),
        };
        // What nobody can read can have changed in any way.
        let read = |text: &str| read(path, text).ok_or(());
        let now = now.as_ref().map(|text| read(text.as_str())).transpose();
        let before = before.map(|text| text.map(|text| read(text.as_str())).transpose());
        let difference = match (before, now) {
            (Some(Ok(before)), Ok(now)) => Difference::new(before.as_ref(), now.as_ref()),
            (None, Ok(now)) => Difference::unknown(now.as_ref()),
            _ => Difference::unknown(None),
        };
        changed.insert(path.clone(), difference);
    }
    changed.retain(|_, difference| !difference.is_nothing());
    Ok(Found::new(changed, open))
}

/// How the files of a language hang together.
pub trait Links {
    /// The files that can import this one. One too many costs time, and none may be missing.
    fn importers(&self, file: &ProjectPath) -> Vec<ProjectPath>;

    /// The files to which this import path can lead in `importer`.
    fn targets(&self, path: &str, importer: &ProjectPath) -> Vec<ProjectPath>;

    /// Is this file one of them? It can also be one when nobody knows where the path leads.
    fn leads(&self, path: &str, importer: &ProjectPath, file: &ProjectPath) -> bool;

    /// What these files take and show now. Nothing for one that nobody can read.
    ///
    /// # Errors
    /// The question is over.
    fn read(&self, files: &[ProjectPath]) -> Result<Vec<Option<Surface>>, Refusal>;
}

/// The files that use what is different in others, those with the fewest imports in between first. Of these the first are
/// those that have a word of what is different, and then the nearest, see [`ProjectPath::nearness`].
///
/// # Errors
/// The question is over.
pub fn dependents(
    context: &Context,
    language: Language,
    links: &impl Links,
    changed: &BTreeMap<ProjectPath, Difference>,
) -> Answer<Vec<ProjectPath>> {
    let mut way = Way {
        context,
        links,
        seen: HashMap::new(),
        reached: BTreeMap::new(),
    };
    let mut different = way.step(changed, 1)?;
    let everywhere = changed.values().flat_map(|one| &one.everywhere);
    let everywhere: BTreeSet<_> = everywhere.cloned().collect();
    let found = match everywhere.is_empty() {
        true => Found::new(Vec::new(), Vec::new()),
        false => context.scan(language, has_one(&everywhere, language))?,
    };
    found.and_then(|files| {
        let files = files.into_iter().map(|(file, ())| file).collect();
        for (file, more) in way.without_import(files, &everywhere)? {
            different.entry(file).or_default().learn(more);
        }
        let mut distance = 2;
        while !different.is_empty() {
            different = way.step(&different, distance)?;
            distance += 1;
        }
        let mut reached = way.reached;
        reached.retain(|file, _| !changed.contains_key(file));
        let files = sorted(context, language, reached, changed)?;
        Ok(Found::new(files, Vec::new()))
    })
}

/// Sorts files by the number of imports that lead there.
fn sorted(
    context: &Context,
    language: Language,
    files: BTreeMap<ProjectPath, usize>,
    changed: &BTreeMap<ProjectPath, Difference>,
) -> Result<Vec<ProjectPath>, Refusal> {
    let words = changed.values().flat_map(|one| &one.words);
    let words: BTreeSet<_> = words.cloned().collect();
    let changed: Vec<_> = changed.keys().collect();
    let (files, distances): (Vec<_>, Vec<_>) = files.into_iter().unzip();
    let has_word = match files.len() {
        0 | 1 => Vec::new(),
        _ => context.look_into(&files, has_one(&words, language))?,
    };
    let has_word = has_word.iter().map(|has| matches!(has, Ok(Some(()))));
    let has_word = has_word.chain(iter::repeat(false));
    let mut files: Vec<_> = zip(files, zip(distances, has_word)).collect();
    files.sort_by_cached_key(|(file, (distance, has_word))| {
        (*distance, Reverse(*has_word), file.nearness(&changed))
    });
    Ok(files.into_iter().map(|(file, _)| file).collect())
}

/// Says whether a text has one of these words. A name that no code can use is none.
fn has_one<'w>(
    words: &'w BTreeSet<String>,
    language: Language,
) -> impl Fn(&ProjectPath, &SourceText) -> Option<()> + 'w {
    let words = words.iter().filter(|word| !word.contains(' '));
    let words: Vec<_> = words.map(|word| Word::new(word, language)).collect();
    move |_, text| {
        let mut words = words.iter();
        words.any(|word| word.is_in(text.as_str())).then_some(())
    }
}

/// A file on the way of a change.
struct Seen {
    surface: Surface,
    /// What is different about the names that it imports and declares.
    own: Names,
    /// What of it others see who import this file.
    shown: Difference,
}

/// What comes to a file through its imports.
#[derive(Default)]
struct Arrived {
    /// What is different about the names that it imports.
    own: Names,
    /// What is different about the names that it passes on.
    shown: Difference,
    /// Can an import be wrong whatever the code does with it?
    is_wrong: bool,
    /// Those of the names that it passes on which are new or gone, each with the import path that brings it.
    moved: Vec<(String, String)>,
}

impl Arrived {
    /// `path` brings this from a file about which something is different.
    fn add(&mut self, path: &str, brings: &Brings, news: &Difference, surface: &Surface) {
        self.is_wrong |= news.is_moved;
        match brings {
            Brings::Nothing => {}
            Brings::Object(here) => {
                if let Some(news) = news.as_object() {
                    self.own.learn(here, news);
                }
            }
            Brings::One { name, here } => {
                if let Some(news) = news.about(name) {
                    self.is_wrong |= news.is_moved;
                    self.own.learn(here, news);
                }
            }
            Brings::All { but } => {
                let signatures = surface
                    .declared
                    .values()
                    .flat_map(|shape| shape.uses.iter());
                for (name, _) in surface.uses.iter().chain(signatures) {
                    if !but.contains(name)
                        && let Some(change) = news.about(name)
                    {
                        self.own.learn(name, change);
                    }
                }
            }
            Brings::Names { but } => {
                for (name, news) in &news.names.0 {
                    // What the file has itself counts more.
                    if but.contains(name) || surface.exports.contains_key(name) {
                        continue;
                    }
                    if news.is_moved {
                        self.moved.push((path.to_owned(), name.clone()));
                    }
                    self.shown.names.learn(name, news.clone());
                }
                self.shown.learn(Difference {
                    others: news.others.clone(),
                    ..Difference::default()
                });
            }
        }
    }
}

struct Way<'l, L> {
    context: &'l Context,
    links: &'l L,
    /// Nothing for a file that nobody can read.
    seen: HashMap<ProjectPath, Option<Seen>>,
    /// The files with a use of something that is different, and how many imports lead there.
    reached: BTreeMap<ProjectPath, usize>,
}

impl<L: Links> Way<'_, L> {
    fn read<'f>(
        &mut self,
        files: impl IntoIterator<Item = &'f ProjectPath>,
    ) -> Result<(), Refusal> {
        let new = files.into_iter();
        let new = new.filter(|file| !self.seen.contains_key(*file));
        let new: Vec<_> = new.cloned().collect();
        let surfaces = self.links.read(&new)?;
        for (file, surface) in zip(new, surfaces) {
            let seen = surface.map(|surface| Seen {
                surface,
                own: Names::default(),
                shown: Difference::default(),
            });
            self.seen.insert(file, seen);
        }
        Ok(())
    }

    fn surface(&self, file: &ProjectPath) -> Option<&Surface> {
        let seen = self.seen.get(file)?.as_ref();
        seen.map(|seen| &seen.surface)
    }

    /// Goes from these files to all that import them, and says what is different for those who import these.
    fn step(
        &mut self,
        different: &BTreeMap<ProjectPath, Difference>,
        distance: usize,
    ) -> Result<BTreeMap<ProjectPath, Difference>, Refusal> {
        self.context.check()?;
        let mut importers = BTreeMap::<_, Vec<_>>::new();
        for file in different.keys() {
            for importer in self.links.importers(file) {
                importers.entry(importer).or_default().push(file);
            }
        }
        self.read(importers.keys())?;
        let mut next = BTreeMap::new();
        for (importer, files) in importers {
            let mut arrived = Arrived::default();
            match self.surface(&importer) {
                Some(surface) => {
                    for (path, brings) in &surface.imports {
                        for file in &files {
                            if self.links.leads(path, &importer, file) {
                                for one in brings {
                                    arrived.add(path, one, &different[*file], surface);
                                }
                            }
                        }
                    }
                }
                // Nobody knows what it does with them.
                None => arrived.is_wrong = true,
            }
            arrived.is_wrong = arrived.is_wrong || self.is_doubled(&importer, &arrived.moved)?;
            if let Some(shown) = self.arrive(&importer, arrived, distance) {
                next.insert(importer, shown);
            }
        }
        Ok(next)
    }

    /// Goes to files with one of these words. They can see what is different without an import.
    fn without_import(
        &mut self,
        files: Vec<ProjectPath>,
        words: &BTreeSet<String>,
    ) -> Result<BTreeMap<ProjectPath, Difference>, Refusal> {
        self.read(&files)?;
        let mut next = BTreeMap::new();
        for file in files {
            let mut arrived = Arrived {
                is_wrong: true,
                ..Arrived::default()
            };
            if let Some(surface) = self.surface(&file) {
                // A name that the file imports is something else.
                let brought = surface.brought();
                let names = words.iter();
                let names = names.filter(|name| !brought.contains_key(name.as_str()));
                let declared = surface.declared.iter();
                let declared = declared.filter(|(_, shape)| shape.has_word(words));
                for name in names.chain(declared.map(|(name, _)| name)) {
                    arrived.own.learn(name, News::ALL);
                }
            }
            if let Some(shown) = self.arrive(&file, arrived, 1) {
                next.insert(file, shown);
            }
        }
        Ok(next)
    }

    /// Something is different for a file. Says what of it is new for those who import that one.
    fn arrive(
        &mut self,
        file: &ProjectPath,
        arrived: Arrived,
        distance: usize,
    ) -> Option<Difference> {
        let seen = self.seen.get_mut(file).and_then(Option::as_mut);
        let used = seen.as_ref().is_some_and(|seen| {
            seen.surface
                .uses
                .iter()
                .any(|(name, taken)| arrived.own.meets(name, taken))
        });
        if arrived.is_wrong || used {
            self.reached.entry(file.clone()).or_insert(distance);
        }
        let Seen {
            surface,
            own,
            shown,
        } = seen?;
        for (name, news) in arrived.own.0 {
            own.learn(&name, news);
        }
        surface.hand_on(own);
        let mut more = arrived.shown;
        for (name, here) in &surface.exports {
            if let Some(news) = own.0.get(here) {
                more.names.learn(name, news.clone());
            }
        }
        Some(shown.learn(more)).filter(|new| !new.is_nothing())
    }

    /// Does a file get one of these names by another path, too? `export * from "./cart"` beside `export * from "./order"`
    /// is wrong as soon as both have a `total`.
    fn is_doubled(
        &mut self,
        file: &ProjectPath,
        moved: &[(String, String)],
    ) -> Result<bool, Refusal> {
        for (path, name) in moved {
            let files = self.passed_on(file, Some(path));
            if files.is_empty() {
                continue;
            }
            // Two paths around a cycle can lead to the same declaration.
            let origins = self.origins(self.links.targets(path, file), name, None)?;
            if self
                .origins(files, name, Some(file))?
                .iter()
                .any(|other| !origins.contains(other))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn origins(
        &mut self,
        mut files: Vec<ProjectPath>,
        name: &str,
        skip: Option<&ProjectPath>,
    ) -> Result<HashSet<ProjectPath>, Refusal> {
        let mut origins = HashSet::new();
        let mut seen: HashSet<_> = skip.into_iter().cloned().collect();
        while let Some(next) = files.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            self.read([&next])?;
            let surface = self.surface(&next);
            if surface.is_some_and(|surface| surface.exports.contains_key(name)) {
                origins.insert(next);
            } else {
                files.extend(self.passed_on(&next, None));
            }
        }
        Ok(origins)
    }

    /// The files of which this one passes on all names by another path than `but`.
    fn passed_on(&self, file: &ProjectPath, but: Option<&str>) -> Vec<ProjectPath> {
        let paths = self.surface(file).into_iter().flat_map(Surface::passing);
        let paths = paths.filter(|(path, _)| Some(*path) != but);
        let files = paths.flat_map(|(path, _)| self.links.targets(path, file));
        files.collect()
    }
}

#[cfg(test)]
mod tests;
