//! What is wrong in files, and what a change in them has broken in others.
//!
//! What takes a compiler longest is to read everything that a file leads to. So it is asked once, and gets one look after
//! the other. First come the files of the question as they are, then those in which something is wrong as they were before
//! the change. After that come the files that use what has changed. There can be thousands of them, so the nearest come
//! first, and each look has only so many as fit into the time that is left.
//!
//! After each of these looks there is an answer, and it counts when nothing better comes in time.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::mem;
use std::panic::resume_unwind;
use std::sync::Arc;
use std::thread::{self, Scope, ScopedJoinHandle};
use std::time::Duration;

use oma_code_core::question;
use oma_code_core::{
    About, Answer, Before, Change, Checked, Context, Diagnostic, Elsewhere, Engine, Found,
    Language, Look, Open, Operation, Problem, ProjectPath, Reason, Refusal, Reply, Severity,
    SourceText, Why, search, with_room,
};

use super::{Desk, Results, in_doubt, invalid, leaves_open, one_each, parts, unsupported};
use crate::elsewhere::Report;

/// So many of the files that use something are looked at first. After that it is known how long one takes.
const FIRST: usize = 24;

/// No look has more than so many times the files of the last one, because it can go slower than that.
const GROWTH: usize = 4;

/// What stands in files. One with nothing is not there.
type Texts = BTreeMap<ProjectPath, Option<Arc<SourceText>>>;

/// What a question about errors asks for.
struct Asked {
    severity: Severity,
    limit: usize,
    has_dependents: bool,
    /// The files of the change, of all languages.
    changed: Vec<ProjectPath>,
    /// Those that were given with an earlier text, as they were and as they are.
    before: Texts,
    now: Texts,
    /// When the answer has to be there, counted from the question on.
    until: Duration,
    /// All files of the question. What is wrong in them is told as such, also when they use something of the others.
    own: HashSet<ProjectPath>,
}

impl Asked {
    /// After this nobody begins with another file. What is left is for a look at the state before.
    fn begins_until(&self) -> Duration {
        self.until * 2 / 3
    }

    /// Of one language, for its compiler. What no compiler looks at can still be read by an import in TypeScript.
    fn texts(&self, language: Language, is_before: bool) -> Texts {
        let texts = if is_before { &self.before } else { &self.now };
        let is_read = |path: &ProjectPath| {
            Language::checking(path).unwrap_or(Language::TypeScript) == language
        };
        let texts = texts.iter().filter(|(path, _)| is_read(path));
        texts
            .map(|(path, text)| (path.clone(), text.clone()))
            .collect()
    }
}

/// What the compiler of one language has to do.
#[derive(Debug, Default)]
struct Part {
    /// The files of the question.
    own: Vec<ProjectPath>,
    /// Those that have changed. Not all of them are there.
    changes: Vec<Change>,
}

/// What is known by now, of all languages.
#[derive(Debug, Default)]
struct Known {
    own: Vec<Diagnostic>,
    open: Vec<Open>,
    excluded: Vec<ProjectPath>,
    /// The changed files for which nobody has looked for others that use them.
    waiting: Vec<ProjectPath>,
    /// Those others, the nearest first.
    users: Vec<ProjectPath>,
    state: BTreeMap<ProjectPath, State>,
    /// What is wrong in them, and was not before.
    broken: Vec<Diagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Unseen,
    /// Something is wrong there, and nobody has looked yet whether it was before.
    Undecided,
    /// The compiler said something about it, or why it cannot.
    Seen,
}

impl Known {
    /// Adds each gap once. Even a repeated gap means this look is incomplete.
    fn add_open(&mut self, open: Vec<Open>) -> BTreeSet<ProjectPath> {
        let mut new = BTreeSet::new();
        for one in open {
            new.insert(one.path.clone());
            if !self.open.contains(&one) {
                self.open.push(one);
            }
        }
        new
    }

    fn set(&mut self, path: &ProjectPath, state: State) {
        self.state.insert(path.clone(), state);
    }

    fn in_state(&self, state: State) -> impl Iterator<Item = &ProjectPath> {
        self.users
            .iter()
            .filter(move |path| self.state.get(*path) == Some(&state))
    }

    /// Nobody can look any further. When that is not for lack of time, it is open for this reason.
    fn give_up(&mut self, language: Language, refusal: &Refusal) {
        if refusal.reason == Reason::TimeLimit {
            return;
        }
        let why = leaves_open(refusal.reason).unwrap_or(Why::Undecided);
        let here = |path: &ProjectPath| Language::checking(path) == Some(language);
        let mut left: Vec<_> = self.waiting.extract_if(.., |path| here(path)).collect();
        for (path, state) in &mut self.state {
            if here(path) && mem::replace(state, State::Seen) != State::Seen {
                left.push(path.clone());
            }
        }
        let open = left.into_iter();
        let open = open.map(|path| Open::file(path, why, refusal.message.clone()));
        self.add_open(open.collect());
    }

    /// What there was no time for. There can be thousands of these files, so only the first is named, and how many more
    /// there are.
    fn late(&self) -> Vec<Open> {
        let late = |files: Vec<&ProjectPath>, what: &str| {
            let (first, others) = files.split_first()?;
            let more = match others.len() {
                0 => String::new(),
                1 => " and 1 more file".to_owned(),
                more => format!(" and {more} more files"),
            };
            let message = format!("there was no time left to {what} {first}{more}");
            Some(Open::file((*first).clone(), Why::Late, message))
        };
        let undecided = "find out what is new among the errors in";
        let late = [
            late(self.waiting.iter().collect(), "find all files that use"),
            late(self.in_state(State::Undecided).collect(), undecided),
            late(self.in_state(State::Unseen).collect(), "look at"),
        ];
        late.into_iter().flatten().collect()
    }

    fn answer(&self, asked: &Asked) -> (Found<Vec<Problem>>, About) {
        let problem = |elsewhere| {
            move |found: &Diagnostic| Problem {
                found: found.clone(),
                elsewhere,
            }
        };
        let mut own: Vec<_> = self.own.iter().map(problem(false)).collect();
        own.sort_by(|a, b| {
            let (a, b) = (&a.found, &b.found);
            (&a.path, a.span.from, a.severity).cmp(&(&b.path, b.span.from, b.severity))
        });
        let found = Found::new(own, self.open.clone()).cut(asked.limit);
        let found = found.with_open(self.late()).map(|mut all| {
            all.extend(self.broken.iter().map(problem(true)));
            all
        });
        let report = Report {
            changed: asked.changed.iter().collect(),
            is_compared: !asked.before.is_empty(),
            errors: self.broken.iter().collect(),
            files: self.state.len(),
            has_more: !self.waiting.is_empty(),
            unseen: self.in_state(State::Unseen).collect(),
            undecided: self.in_state(State::Undecided).collect(),
        };
        let elsewhere = asked.has_dependents.then(|| Elsewhere {
            files: self.state.len(),
            text: report.text(),
        });
        let about = About {
            excluded: self.excluded.clone(),
            elsewhere,
            ..About::default()
        };
        (found, about)
    }
}

impl Desk<'_> {
    pub(super) fn diagnostics(&mut self, asked: &question::Diagnostics) -> Answer<Vec<Problem>> {
        let before = self.before(asked)?;
        let (mut of_language, open) = parts(self.to_check(asked, &before)?);
        let mut known = Known {
            open,
            ..Known::default()
        };
        if asked.dependents {
            self.add_changes(&mut of_language, &before, &mut known)?;
        }
        self.allow(Operation::Diagnostics, of_language.keys().copied());
        let context: &_ = self.context;
        let time = context.limits().time;
        let within = asked.within_ms.map(u64::from).map(Duration::from_millis);
        let texts = before
            .keys()
            .map(|path| (path.clone(), context.read(path).ok()));
        let changes = of_language.values().flat_map(|part| &part.changes);
        let asked = Asked {
            severity: asked.severity.unwrap_or(Severity::Error),
            limit: asked.limit.unwrap_or(usize::MAX),
            has_dependents: asked.dependents,
            changed: changes.map(|change| change.path.clone()).collect(),
            now: texts.collect(),
            before,
            until: within.map_or(time, |within| within.min(time)),
            own: of_language
                .values()
                .flat_map(|part| part.own.iter().cloned())
                .collect(),
        };
        self.check(&asked, of_language, &mut known)?;
        let (found, about) = known.answer(&asked);
        self.about = about;
        Ok(found)
    }

    /// The earlier texts of the question.
    fn before(&self, asked: &question::Diagnostics) -> Result<Texts, Refusal> {
        let root = self.context.root();
        let mut texts = Texts::new();
        for old in &asked.baseline {
            let path = match root.locate(&old.path) {
                Err(refusal) if refusal.reason == Reason::NoSuchFile => {
                    // Whoever uses a file that is gone has an error now.
                    let path = root.name_of(&old.path).filter(|_| asked.dependents);
                    match path {
                        Some(path) => path,
                        // The answer says so because of `paths`.
                        None if asked.paths.contains(&old.path) => continue,
                        None => return Err(refusal),
                    }
                }
                path => path?,
            };
            let text = old.text.as_deref();
            texts.insert(path, text.map(|text| Arc::new(SourceText::new(text))));
        }
        Ok(texts)
    }

    /// The files of the question that a compiler looks at, by language.
    fn to_check(
        &self,
        asked: &question::Diagnostics,
        before: &Texts,
    ) -> Answer<BTreeMap<Language, Part>> {
        let root = self.context.root();
        let is_there = |path: &&ProjectPath| root.absolute(path).is_file();
        let mut written = asked.paths.clone();
        if asked.dependents {
            // There is nothing to look at in a file that is gone, and it is no surprise either.
            written.retain(|path| {
                let path = root.name_of(path);
                path.is_none_or(|path| !before.contains_key(&path) || is_there(&&path))
            });
        }
        let changed = before.keys().filter(is_there);
        let files = match (&*written, asked.dependents) {
            ([], true) if !before.is_empty() => Found::new(Vec::new(), Vec::new()),
            ([], _) => return Err(invalid("say which files or folders: with `paths`")),
            (written, _) => search::select(self.context, written, None, false)?,
        };
        // In a folder there can be anything. A file that the question names itself has to have a compiler.
        let named = written.iter().filter_map(|path| root.locate(path).ok());
        let strange = named.filter(|path| Language::checking(path).is_none() && is_there(&path));
        let strange: Vec<_> = strange.collect();
        files.and_then(|mut files| {
            let more: Vec<_> = changed.filter(|path| !files.contains(path)).collect();
            if let (Some(path), false) = (more.first(), asked.dependents) {
                return Err(invalid(format!(
                    "`baseline` has {path}, and `paths` does not"
                )));
            }
            files.extend(more.into_iter().cloned());
            files.sort();
            let mut of_language = BTreeMap::<_, Part>::new();
            for file in files {
                if let Some(language) = Language::checking(&file) {
                    of_language.entry(language).or_default().own.push(file);
                }
            }
            let is_gone =
                |path: &ProjectPath| Language::checking(path).is_some() && !is_there(&path);
            if of_language.is_empty() && !before.keys().any(is_gone) {
                if let Some(path) = strange.first() {
                    return Err(unsupported(path));
                }
                let message = format!("no compiler here looks at a file in {}", written.join(", "));
                return Err(Refusal::new(Reason::Unsupported, message));
            }
            let open = strange.into_iter().map(|path| {
                let message = format!("no compiler here looks at {path}");
                Open::file(path, Why::Undecided, message)
            });
            Ok(Found::new(of_language, open.collect()))
        })
    }

    /// Adds the files that have changed: those with an earlier text that is another one, or without any all of the question.
    fn add_changes(
        &self,
        of_language: &mut BTreeMap<Language, Part>,
        before: &Texts,
        known: &mut Known,
    ) -> Result<(), Refusal> {
        if before.is_empty() {
            for part in of_language.values_mut() {
                let changes = part.own.iter().map(|path| Change {
                    path: path.clone(),
                    before: Before::Unknown,
                });
                part.changes = changes.collect();
            }
        }
        for (path, text) in before {
            let is_same = match (self.context.read(path), text) {
                (Ok(now), Some(before)) => now.as_str() == before.as_str(),
                (Err(unread), None) => unread.reason == Reason::NoSuchFile,
                _ => false,
            };
            if is_same {
                continue;
            }
            let Some(language) = Language::checking(path) else {
                let message = format!("nobody here knows which files use {path}");
                known.add_open(vec![Open::file(path.clone(), Why::Undecided, message)]);
                continue;
            };
            of_language
                .entry(language)
                .or_default()
                .changes
                .push(Change {
                    path: path.clone(),
                    before: text.clone().map_or(Before::Nothing, Before::Text),
                });
        }
        let changes = of_language.values().flat_map(|part| &part.changes);
        known.waiting = changes.map(|change| change.path.clone()).collect();
        Ok(())
    }

    /// Asks the compilers. First each about its files of the question. The last of them goes on with those that use
    /// something, because it has read a good part of them already, and then the others are asked once more.
    ///
    /// # Errors
    /// None of them says anything about the files of the question, or something ends it before all have.
    fn check(
        &mut self,
        asked: &Asked,
        mut of_language: BTreeMap<Language, Part>,
        known: &mut Known,
    ) -> Result<(), Refusal> {
        let own = of_language.iter().filter(|(_, part)| !part.own.is_empty());
        let mut own: Vec<_> = own.map(|(language, _)| *language).collect();
        let last = own.pop();
        let (mut refused, mut is_answered) = (None, own.is_empty() && last.is_none());
        let has_changes = |(_, part): (&Language, &Part)| !part.changes.is_empty();
        for language in own.into_iter().chain(last) {
            let is_last = Some(language) == last;
            let mut left = of_language.iter().filter(|(one, _)| **one != language);
            self.context.set_followed(!is_last || left.any(has_changes));
            let part = &of_language[&language];
            match self.visit(language, part, true, is_last, asked, known) {
                Ok(()) => is_answered = true,
                Err(refusal) => {
                    let Some(why) = leaves_open(refusal.reason) else {
                        return Err(refusal);
                    };
                    let open = part.own.iter();
                    let open =
                        open.map(|path| Open::file(path.clone(), why, refusal.message.clone()));
                    known.add_open(open.collect());
                    // Its answer about others would be the same.
                    known
                        .waiting
                        .retain(|path| Language::checking(path) != Some(language));
                    of_language.remove(&language);
                    refused.get_or_insert(refusal);
                }
            }
            if is_last {
                of_language.remove(&language);
            }
        }
        if let (Some(refusal), false) = (refused, is_answered) {
            return Err(refusal);
        }
        of_language.retain(|_, part| !part.changes.is_empty());
        while let Some((language, part)) = of_language.pop_first() {
            self.context.set_followed(!of_language.is_empty());
            self.visit(language, &part, false, true, asked, known)?;
        }
        Ok(())
    }

    /// Asks one compiler about its files of the question, about those that use something, or about both.
    fn visit(
        &mut self,
        language: Language,
        part: &Part,
        has_own: bool,
        goes_on: bool,
        asked: &Asked,
        known: &mut Known,
    ) -> Result<(), Refusal> {
        let engine = self.engine(language);
        let (said, is_own_done) = thread::scope(|scope| {
            let mut visit = Visit {
                context: self.context,
                engine,
                asked,
                known,
                early: self.early,
                language,
                changes: if goes_on { &part.changes } else { &[] },
                search: None,
                is_own_done: !has_own,
                step: Step::Own,
                files: Vec::new(),
                begin: Duration::ZERO,
                is_before: false,
                pace: None,
            };
            let first = match has_own {
                true => {
                    visit.search_beside(scope);
                    Ok(Some(visit.look(part.own.clone(), false)))
                }
                false => visit.others(),
            };
            let said = first.and_then(|first| match first {
                Some(first) => {
                    engine.diagnostics(self.context, first, &mut |found| visit.hear(found))
                }
                None => Ok(Found::new((), Vec::new())),
            });
            (said, visit.is_own_done)
        });
        match said {
            Ok(said) => {
                known.add_open(parts(said).1);
                Ok(())
            }
            // What is known about the files of the question stays.
            Err(refusal) if is_own_done && refusal.reason != Reason::Cancelled => {
                known.give_up(language, &refusal);
                Ok(())
            }
            Err(refusal) => Err(refusal),
        }
    }
}

/// What the next words of a compiler are about.
enum Step {
    /// The files of the question.
    Own,
    /// The same as they were. This is what was said about them as they are.
    OwnBefore(Vec<(ProjectPath, Vec<Diagnostic>)>),
    /// Some of those that use something.
    Others,
    OthersBefore(Vec<(ProjectPath, Vec<Diagnostic>)>),
}

/// One compiler at work.
struct Visit<'v> {
    context: &'v Context,
    engine: &'v dyn Engine,
    asked: &'v Asked,
    known: &'v mut Known,
    early: &'v super::Early<'v>,
    language: Language,
    /// Those for which others are looked at, too.
    changes: &'v [Change],
    /// Somebody looks for these others already, see [`search_beside`](Self::search_beside).
    search: Option<(Needed, ScopedJoinHandle<'v, Answer<Vec<ProjectPath>>>)>,
    is_own_done: bool,
    step: Step,
    /// The files of this look, and when it began.
    files: Vec<ProjectPath>,
    begin: Duration,
    /// Does the compiler have the texts from before the change?
    is_before: bool,
    /// How many files the last look at those that use something had, and how long it took.
    pace: Option<(usize, Duration)>,
}

/// Work beside other work ends when this is gone.
struct Needed(Arc<Context>);

impl Drop for Needed {
    fn drop(&mut self) {
        self.0.leave();
    }
}

impl<'v> Visit<'v> {
    /// To find the files that use something, the search reads all files of the project. The compiler has its first look
    /// meanwhile, and that takes one thread for the most part. After an edit inside of a body the search ends at once.
    fn search_beside(&mut self, scope: &'v Scope<'v, '_>) {
        let (engine, changes) = (self.engine, self.changes);
        if changes.is_empty() || !engine.searches_beside() || self.left().is_zero() {
            return;
        }
        // What is wrong in the files of the question is more urgent.
        let context = Arc::new(self.context.beside(self.asked.until / 5));
        let needed = Needed(context.clone());
        let search = move || with_room(|| engine.dependents(&context, changes));
        // Without another thread it only takes longer.
        let search = thread::Builder::new().spawn_scoped(scope, search);
        self.search = search.ok().map(|search| (needed, search));
    }

    fn look(&mut self, files: Vec<ProjectPath>, is_before: bool) -> Look {
        self.files.clone_from(&files);
        self.begin = self.context.elapsed();
        let texts = if mem::replace(&mut self.is_before, is_before) == is_before {
            Texts::new()
        } else {
            self.asked.texts(self.language, is_before)
        };
        Look {
            files,
            texts,
            is_compared: !self.asked.texts(self.language, true).is_empty(),
        }
    }

    /// Hears about the files of the last look and says what comes next.
    fn hear(&mut self, found: Found<Vec<Checked>>) -> Result<Option<Look>, Refusal> {
        let files = mem::take(&mut self.files);
        let (checked, open) = parts(one_each(found, files.len())?);
        let said = files.into_iter().zip(checked);
        match mem::replace(&mut self.step, Step::Others) {
            Step::Own => {
                self.known.add_open(open);
                let (mut now, mut worth) = (Vec::new(), Vec::new());
                for (path, checked) in said {
                    let Checked::Analysed(mut found) = checked else {
                        self.known.excluded.push(path);
                        continue;
                    };
                    found.retain(|one| one.severity <= self.asked.severity);
                    // Where nothing is wrong now, nothing is new, and in an empty file nothing was wrong before.
                    let has_text = |text: &Option<Arc<SourceText>>| {
                        text.as_ref().is_some_and(|text| !text.as_str().is_empty())
                    };
                    if !found.is_empty() && self.asked.before.get(&path).is_some_and(has_text) {
                        worth.push(path.clone());
                    }
                    now.push((path, found));
                }
                if !worth.is_empty() {
                    self.step = Step::OwnBefore(now);
                    return Ok(Some(self.look(worth, true)));
                }
                self.keep_own(now, BTreeMap::new());
            }
            Step::OwnBefore(now) => {
                // Most of it is true for both texts. A place in the earlier one is none in that of today.
                for mut gap in open {
                    let what = |one: &Open| (one.path.clone(), one.why, one.message.clone());
                    let mut known = self.known.open.iter();
                    if !known.any(|known| what(known) == what(&gap)) {
                        gap.at = gap
                            .at
                            .filter(|_| !self.asked.before.contains_key(&gap.path));
                        self.known.open.push(gap);
                    }
                }
                self.keep_own(now, said.collect());
            }
            Step::Others => {
                let took = self.context.elapsed().saturating_sub(self.begin);
                self.pace = Some((said.len(), took));
                self.known.add_open(open);
                let is_compared = !self.asked.before.is_empty();
                let mut now = Vec::new();
                for (path, checked) in said {
                    let Checked::Analysed(mut found) = checked else {
                        // Nobody asked about it, so nobody has to know that.
                        self.known.state.remove(&path);
                        continue;
                    };
                    found.retain(|one| one.severity == Severity::Error);
                    if found.is_empty() {
                        self.known.set(&path, State::Seen);
                    } else {
                        self.known.set(&path, State::Undecided);
                        now.push((path, found));
                    }
                }
                if is_compared && !now.is_empty() {
                    self.tell();
                    let files = now.iter().map(|(path, _)| path.clone()).collect();
                    self.step = Step::OthersBefore(now);
                    return Ok(Some(self.look(files, true)));
                }
                self.keep_others(now, &BTreeMap::new());
            }
            Step::OthersBefore(mut now) => {
                // Where the compiler fails, nobody knows what is new.
                let failed = self.known.add_open(open);
                now.retain(|(path, _)| {
                    let is_known = !failed.contains(path);
                    if !is_known {
                        self.known.set(path, State::Seen);
                    }
                    is_known
                });
                self.keep_others(now, &said.collect());
            }
        }
        self.others()
    }

    /// Keeps what is new in the files of the question.
    fn keep_own(
        &mut self,
        now: Vec<(ProjectPath, Vec<Diagnostic>)>,
        mut before: BTreeMap<ProjectPath, Checked>,
    ) {
        for (path, now) in now {
            let text = self.asked.before.get(&path).and_then(Option::as_ref);
            let new = match (before.remove(&path), text) {
                (Some(Checked::Analysed(before)), Some(text)) => {
                    new_since(self.context, &path, now, text, &before)
                }
                _ => now,
            };
            for found in new {
                match in_doubt(&found) {
                    Some(doubt) => self.known.open.push(doubt),
                    None => self.known.own.push(found),
                }
            }
        }
        self.is_own_done = true;
    }

    /// Keeps what is new in files that nobody has touched. An error that was there before stands where it stood. Its words
    /// can be others, because they often say what the changed thing is now.
    fn keep_others(
        &mut self,
        now: Vec<(ProjectPath, Vec<Diagnostic>)>,
        before: &BTreeMap<ProjectPath, Checked>,
    ) {
        for (path, now) in now {
            self.known.set(&path, State::Seen);
            let old = match before.get(&path) {
                Some(Checked::Analysed(old)) => old.as_slice(),
                Some(Checked::Excluded) => {
                    let message = format!(
                        "the project excluded {path} before, so nobody knows which errors are new"
                    );
                    self.known
                        .add_open(vec![Open::file(path, Why::Undecided, message)]);
                    continue;
                }
                None => &[],
            };
            let place = |one: &Diagnostic| (one.span.from, one.code.clone());
            let old: HashSet<_> = old.iter().map(place).collect();
            for found in now.into_iter().filter(|one| !old.contains(&place(one))) {
                match in_doubt(&found) {
                    Some(doubt) => self.known.open.push(doubt),
                    None => self.known.broken.push(found),
                }
            }
        }
    }

    /// The next of the files that use something, if there are any and there is time.
    fn others(&mut self) -> Result<Option<Look>, Refusal> {
        if self.changes.is_empty() {
            return Ok(None);
        }
        self.tell();
        let is_waiting = |path: &ProjectPath| self.known.waiting.contains(path);
        if self.changes.iter().any(|change| is_waiting(&change.path)) {
            if self.left().is_zero() {
                return Ok(None);
            }
            self.find_users()?;
            self.tell();
        }
        let of_language = |path: &&ProjectPath| Language::checking(path) == Some(self.language);
        let unseen = self.known.in_state(State::Unseen).filter(of_language);
        let files: Vec<_> = unseen.take(self.room()).cloned().collect();
        self.step = Step::Others;
        Ok((!files.is_empty()).then(|| self.look(files, false)))
    }

    fn find_users(&mut self) -> Result<(), Refusal> {
        let beside = self.search.take().map(|(needed, search)| {
            let found = search.join().unwrap_or_else(|panic| resume_unwind(panic));
            self.context.join(&needed.0);
            found
        });
        let found = match beside {
            Some(Ok(found)) => found,
            // Beside the other work it came to nothing. When the question is over, it says so once more.
            _ => self.engine.dependents(self.context, self.changes)?,
        };
        let (users, open) = parts(found);
        self.known.add_open(open);
        let changed: HashSet<_> = self.changes.iter().map(|change| &change.path).collect();
        self.known.waiting.retain(|path| !changed.contains(path));
        for path in users {
            if !self.asked.own.contains(&path)
                && !changed.contains(&path)
                && !self.known.state.contains_key(&path)
            {
                self.known.set(&path, State::Unseen);
                self.known.users.push(path);
            }
        }
        Ok(())
    }

    fn left(&self) -> Duration {
        self.asked
            .begins_until()
            .saturating_sub(self.context.elapsed())
    }

    /// How many files the next look can have.
    fn room(&self) -> usize {
        fitting(self.pace, self.left())
    }

    /// Hands out what is known. When a program of the question was ended, something can be missing in it.
    fn tell(&self) {
        if self.context.over().is_none() {
            let (found, about) = self.known.answer(self.asked);
            let answer = Ok(found.map(Results::Diagnostics));
            let left = self.asked.until.saturating_sub(self.context.elapsed());
            (self.early)(Reply::new(self.context, answer).with(about), left);
        }
    }
}

/// So many files are looked at in the time that is left, when the last look had so many and took so long. Where something is
/// wrong now, the compiler has to look at the time before the change as well, so half of the time is for that.
fn fitting(last: Option<(usize, Duration)>, left: Duration) -> usize {
    match last {
        _ if left.is_zero() => 0,
        None => FIRST,
        Some((files, took)) => {
            let times = left.as_secs_f64() / took.as_secs_f64().max(0.001) / 2.0;
            (files as f64 * times.min(GROWTH as f64)) as usize
        }
    }
}

/// What a compiler says now and did not say before. An edit moves lines, so the places say nothing:
/// the same message counts as often as it came before. Of several equal ones the new are those in a
/// line that is new.
fn new_since(
    context: &Context,
    path: &ProjectPath,
    now: Vec<Diagnostic>,
    old_text: &SourceText,
    old: &[Diagnostic],
) -> Vec<Diagnostic> {
    type Kind<'a> = (Severity, Option<&'a str>, &'a str);
    fn kind(found: &Diagnostic) -> Kind<'_> {
        (found.severity, found.code.as_deref(), &found.message)
    }
    let mut known = BTreeMap::<Kind<'_>, Vec<&str>>::new();
    for found in old {
        let line = old_text.line(found.span.from.line()).unwrap_or_default();
        known.entry(kind(found)).or_default().push(line.trim());
    }
    // First those with the same line take their counterpart away, then the others take what is left.
    let mut rest = Vec::new();
    for (number, found) in now.iter().enumerate() {
        let line = context.line(path, found.span.from).unwrap_or_default();
        let lines = known.get_mut(&kind(found));
        let same = lines.and_then(|lines| {
            let at = lines.iter().position(|known| *known == line.trim())?;
            Some(lines.swap_remove(at))
        });
        if same.is_none() {
            rest.push(number);
        }
    }
    rest.retain(|number| {
        let lines = known.get_mut(&kind(&now[*number]));
        lines.and_then(Vec::pop).is_none()
    });
    let is_new = |number: usize| rest.binary_search(&number).is_ok();
    let now = now.iter().enumerate();
    now.filter(|(number, _)| is_new(*number))
        .map(|(_, found)| found.clone())
        .collect()
}

#[cfg(test)]
mod tests;
