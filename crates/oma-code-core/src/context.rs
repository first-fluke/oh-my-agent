//! What an engine works with while it answers one question.

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::hash::Hash;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::files::{self, Listed};
use crate::git::{Repository, Tracked};
use crate::guard;
use crate::limits::Bounds;
use crate::named::{self, Index};
use crate::packs::Packs;
use crate::process::{OwnWork, Programs};
use crate::states::{Inside, States};
use crate::system::exact_disk;
use crate::threads::parallel_with;
use crate::{
    Answer, Found, Language, Limits, Line, MemoryStatus, Open, Position, ProjectPath, Reason,
    Refusal, Root, SourceText, Started, Why, Word, parallel,
};

/// Larger files are not read. No source file is near it, and offsets in a text have 32 bits.
const LARGEST_FILE: u64 = 512 * 1024 * 1024;

/// To look for more places one by one can cost as much as to list the whole project.
const MOST_PLACES: usize = 100;

/// A program that OMA brings along, in one pinned version. The Dart SDK is none: it is the one of the
/// project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tool {
    /// The compiler of TypeScript 7 in Rust.
    Tsrs,
}

/// Where the programs lie that OMA brings along.
#[derive(Debug, Clone)]
pub struct Tools {
    folder: PathBuf,
}

impl Tools {
    pub fn in_folder(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// Everything lies here that OMA brings along beside `oma-code`.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// # Errors
    /// The program is not there.
    pub fn find(&self, tool: Tool) -> Result<PathBuf, Refusal> {
        let (name, file) = match tool {
            Tool::Tsrs => ("tsrs", "tsrs/tsrs"),
        };
        let path = self
            .folder
            .join(file)
            .with_extension(std::env::consts::EXE_EXTENSION);
        if path.is_file() {
            Ok(path)
        } else {
            Err(Refusal::new(
                Reason::NotInstalled,
                format!("`{name}` is not installed at {}", path.display()),
            ))
        }
    }
}

/// One question on its way: the project, the texts that were read for it, and its limits.
///
/// It is made for the question and dropped after the answer.
#[derive(Debug)]
pub struct Context {
    root: Root,
    tools: Tools,
    bounds: Bounds,
    /// When the question began, as the disk writes it down.
    began: SystemTime,
    ends_with_question: AtomicBool,
    is_followed: AtomicBool,
    programs: Arc<Programs>,
    later: Arc<Later>,
    listed: Arc<Once<Listed>>,
    /// See [`is_listed`](Self::is_listed).
    has_listed: AtomicBool,
    /// The list of a part of the project, when nobody has needed all of it before.
    part: Arc<OnceLock<Listed>>,
    ignored: Arc<Once<Vec<ProjectPath>>>,
    index: Arc<OnceLock<Option<Arc<Index>>>>,
    texts: Arc<Texts>,
    outside: Arc<Store<PathBuf, Result<Arc<SourceText>, Refusal>>>,
    /// Only for work [beside](Self::beside) another: when its first pass over files has to begin.
    until: Mutex<Option<Duration>>,
}

/// What takes long and is found out once for the question, by whoever needs it first. That it cannot be found stays, too.
#[derive(Debug)]
struct Once<T> {
    found: OnceLock<Result<T, Refusal>>,
    /// One at a time looks for it.
    turn: Mutex<()>,
}

impl<T> Default for Once<T> {
    fn default() -> Self {
        Self {
            found: OnceLock::new(),
            turn: Mutex::default(),
        }
    }
}

/// What was found out once and stays so for the question.
#[derive(Debug)]
struct Store<K, V>(Mutex<HashMap<K, V>>);

impl<K: Clone + Eq + Hash, V: Clone> Store<K, V> {
    fn new() -> Self {
        Self(Mutex::default())
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<K, V>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn known(&self, key: &K) -> Option<V> {
        self.lock().get(key).cloned()
    }

    fn get(&self, key: &K, make: impl FnOnce() -> V) -> V {
        if let Some(value) = self.known(key) {
            return value;
        }
        // Not under the lock, so that threads can read at the same time. The first one counts.
        let value = make();
        self.lock().entry(key.clone()).or_insert(value).clone()
    }
}

/// The texts of the project.
#[derive(Debug)]
struct Texts {
    kept: Store<ProjectPath, Result<Arc<SourceText>, Unread>>,
    /// See [`tracked`](Self::tracked).
    tracked: OnceLock<Option<Arc<Tracked>>>,
    /// Another way to them than to open the files, as soon as all of these are listed.
    packs: OnceLock<Packs>,
    /// The same for a part of the project that the question is about, when only that is listed.
    packs_of_part: OnceLock<Packs>,
    /// The same for whoever goes from file to file and has no list.
    unlisted: Unlisted,
}

/// For whoever goes from file to file and has no list: whether the files come slowly, and what helps then.
#[derive(Debug, Default)]
struct Unlisted {
    /// How many microseconds longer than usual somebody has waited for files, all threads together.
    waited: AtomicU64,
    /// When that is too long, see [`Packs::worth`].
    worth: OnceLock<Option<Duration>>,
    /// Somebody looks for the packs already.
    is_begun: AtomicBool,
    packs: OnceLock<Option<Packs>>,
}

/// A file that the system knows comes in half of this time, and then the packs save next to nothing. One that a scanner for
/// viruses looks at first takes ten times as long.
const USUAL: Duration = Duration::from_micros(200);

/// To look for the packs takes so long at least.
const LEAST: Duration = Duration::from_millis(5);

/// It takes so long to read the index of a repository with more than a thousand files.
const LARGE: Duration = Duration::from_micros(500);

/// Does it take longer to open a file that the system knows than to unpack its text? On Windows five times as long.
const OPENS_SLOWLY: bool = cfg!(windows);

impl Unlisted {
    /// The folders that somebody has come by.
    fn states(&self) -> Option<&States> {
        self.packs.get()?.as_ref()?.states()
    }

    /// Somebody has waited for a file. Is it time to look for the packs? This is true once.
    fn is_time(&self, waited: Duration, worth: impl FnOnce() -> Option<Duration>) -> bool {
        let micros = |time: Duration| u64::try_from(time.as_micros()).unwrap_or(u64::MAX);
        let longer = |before: u64| {
            let waited = before.saturating_add(micros(waited));
            waited.saturating_sub(micros(USUAL))
        };
        let order = Ordering::Relaxed;
        let waited = longer(self.waited.update(order, order, longer));
        let waited = Duration::from_micros(waited);
        waited >= LEAST
            && self
                .worth
                .get_or_init(worth)
                .is_some_and(|worth| waited >= worth)
            && !self.is_begun.swap(true, order)
    }
}

impl Texts {
    /// All that somebody has found by now.
    fn all_packs(&self) -> impl Iterator<Item = &Packs> {
        let unlisted = self.unlisted.packs.get().and_then(Option::as_ref);
        let all = [self.packs.get(), self.packs_of_part.get(), unlisted];
        all.into_iter().flatten()
    }

    fn read(self: &Arc<Self>, root: &Root, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        self.kept.get(path, || {
            let mut text = SourceText::from_bytes(self.bytes(root, path, Vec::new())?);
            text.shrink();
            Ok(Arc::new(text))
        })
    }

    fn known(&self, path: &ProjectPath) -> Option<Result<Arc<SourceText>, Unread>> {
        self.kept.known(path)
    }

    /// Puts the text of a file into `room` without opening it.
    fn unpack(&self, path: &ProjectPath, room: &mut Vec<u8>) -> Option<()> {
        if let Some(packs) = self.packs.get() {
            return packs.read(path, room);
        }
        // Somebody can also come to files that do not lie in this part.
        if let Some(packs) = self.packs_of_part.get()
            && packs.read(path, room).is_some()
        {
            return Some(());
        }
        self.unlisted.packs.get()?.as_ref()?.read(path, room)
    }

    /// What Git tracks in the repository around the project. Whoever needs it while another one reads it waits for that. Nothing
    /// without a repository, or when nobody can read its index.
    fn tracked(&self, root: &Path) -> Option<&Arc<Tracked>> {
        let read = || {
            let (repository, top, prefix) = Repository::around(root)?;
            let inside = exact_disk(top).map(|_| prefix.as_str());
            repository.tracked(inside).map(Arc::new)
        };
        self.tracked.get_or_init(read).as_ref()
    }

    /// Somebody has waited so long for a file. When files come slowly and nobody has listed them, it is time to look for the
    /// others in the packs.
    fn waited(self: &Arc<Self>, root: &Root, time: Duration) {
        let worth = || Packs::worth(root.path());
        if self.packs.get().is_none() && self.unlisted.is_time(time, worth) {
            self.look_for_packs(root);
        }
    }

    /// A thread looks for the texts of all files in the packs. Nobody waits for it, and until it has found them all go on with
    /// files.
    fn look_for_packs(self: &Arc<Self>, root: &Root) {
        let (texts, root) = (self.clone(), root.clone());
        let look = move || {
            let packs = || Packs::unlisted(root.path(), texts.tracked(root.path())?.clone());
            let _ = texts.unlisted.packs.set(packs());
        };
        // Without another thread it stays as it is.
        let _ = thread::Builder::new().spawn(look);
    }

    /// The bytes of a file, in memory that can be there already.
    fn bytes(
        self: &Arc<Self>,
        root: &Root,
        path: &ProjectPath,
        mut room: Vec<u8>,
    ) -> Result<Vec<u8>, Unread> {
        if self.unpack(path, &mut room).is_some() {
            return Ok(room);
        }
        let began = Instant::now();
        let read = from_disk(&root.absolute(path), path.as_str(), room);
        self.waited(root, began.elapsed());
        read.map_err(|refusal| Unread {
            path: path.clone(),
            reason: refusal.reason,
            message: refusal.message,
        })
    }

    /// Somebody is going to read so many files.
    fn expect(&self, files: usize) {
        for packs in self.all_packs() {
            packs.expect(files);
        }
    }
}

/// Reads the files of a project without its [`Context`], for a compiler with threads of its own. Everybody gets the
/// same texts.
#[derive(Debug, Clone)]
pub struct Reader {
    root: Root,
    texts: Arc<Texts>,
    listed: Arc<Once<Listed>>,
    part: Arc<OnceLock<Listed>>,
}

impl Reader {
    /// See [`Context::read`].
    ///
    /// # Errors
    /// The file does not exist or cannot be read.
    pub fn read(&self, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        self.texts.read(&self.root, path)
    }

    /// Somebody is going to look into so many files.
    pub fn expect(&self, files: usize) {
        self.texts.expect(files);
    }

    /// What `look` finds in a text that nobody needs afterwards. In `room` is memory for it, and for the next one.
    ///
    /// # Errors
    /// The file does not exist or cannot be read.
    pub fn look<T>(
        &self,
        path: &ProjectPath,
        room: &mut Vec<u8>,
        look: impl FnOnce(&SourceText) -> T,
    ) -> Result<T, Unread> {
        if let Some(text) = self.texts.known(path) {
            return text.map(|text| look(&text));
        }
        let bytes = self.texts.bytes(&self.root, path, std::mem::take(room))?;
        let text = SourceText::from_bytes(bytes);
        let found = look(&text);
        give_back(text, room);
        Ok(found)
    }

    /// The names directly in a folder and which of them are folders. Only available after the project was listed, or the part
    /// with this folder, and only when the walk can account for every entry. Without a list also when somebody looks for the
    /// texts of files [on his way](Context::expect_a_walk). For a link or an omitted file the caller must ask the disk.
    pub fn names_in(&self, folder: &ProjectPath) -> Option<Vec<(String, bool)>> {
        let whole = self.listed.found.get();
        let whole = whole.and_then(|listed| listed.as_ref().ok());
        let mut lists = whole.into_iter().chain(self.part.get());
        let names = lists.find_map(|listed| listed.names_in(folder));
        names.or_else(|| self.texts.unlisted.states()?.names_in(folder))
    }
}

/// Leaves the memory of a text for the next one. Not that of an unusually large file: every thread would have one at the end.
fn give_back(text: SourceText, room: &mut Vec<u8>) {
    let bytes = text.into_bytes();
    if bytes.capacity() <= 64 * 1024 {
        *room = bytes;
    }
}

/// A file that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
    pub path: ProjectPath,
    pub reason: Reason,
    pub message: String,
}

impl From<Unread> for Open {
    /// For a file among many: the answer goes on without it and names it.
    fn from(unread: Unread) -> Self {
        Self::file(unread.path, Why::Unread, unread.message)
    }
}

impl From<Unread> for Refusal {
    /// For the file that the question is about: without it there is no answer.
    fn from(unread: Unread) -> Self {
        Self::new(unread.reason, unread.message)
    }
}

impl Context {
    pub fn new(root: Root, tools: Tools, limits: Limits) -> Self {
        Self {
            root,
            tools,
            bounds: Bounds::new(limits),
            began: SystemTime::now(),
            ends_with_question: AtomicBool::new(false),
            is_followed: AtomicBool::new(false),
            programs: Arc::default(),
            later: Arc::default(),
            listed: Arc::default(),
            has_listed: AtomicBool::new(false),
            part: Arc::default(),
            ignored: Arc::default(),
            index: Arc::default(),
            texts: Arc::new(Texts {
                kept: Store::new(),
                tracked: OnceLock::new(),
                packs: OnceLock::new(),
                packs_of_part: OnceLock::new(),
                unlisted: Unlisted::default(),
            }),
            outside: Arc::new(Store::new()),
            until: Mutex::new(None),
        }
    }

    /// For other work on the same question, on a thread beside this one. Both have the same limits, and nobody reads or lists
    /// again what the other one has already. But an answer cannot depend on who of the two was faster: what the other has
    /// [listed](Self::is_listed) changes nothing here before [`join`](Self::join).
    ///
    /// The work beside is the less urgent one. It is given up when this computer is so slow at the moment that its first pass
    /// over files does not even begin `until` this time, counted from the question on. And it is given up when both together
    /// have more than half of the memory that the question may have.
    pub fn beside(&self, until: Duration) -> Self {
        let copy = |is: &AtomicBool| AtomicBool::new(is.load(Ordering::Relaxed));
        Self {
            root: self.root.clone(),
            tools: self.tools.clone(),
            bounds: self.bounds.beside(),
            began: self.began,
            ends_with_question: copy(&self.ends_with_question),
            // The other work goes on, and both count towards the same limit.
            is_followed: AtomicBool::new(true),
            programs: self.programs.clone(),
            later: self.later.clone(),
            listed: self.listed.clone(),
            has_listed: copy(&self.has_listed),
            part: self.part.clone(),
            ignored: self.ignored.clone(),
            index: self.index.clone(),
            texts: self.texts.clone(),
            outside: self.outside.clone(),
            until: Mutex::new(Some(until)),
        }
    }

    /// Gives up what is worked out here. It ends when it asks [`check`](Self::check), and the work [beside](Self::beside) it
    /// goes on.
    pub fn leave(&self) {
        self.bounds.leave();
    }

    /// Asks for the first pass over files of work [beside](Self::beside) another. Later ones are as good as done.
    fn is_too_late(&self) -> bool {
        let mut until = self.until.lock().unwrap_or_else(PoisonError::into_inner);
        until.take().is_some_and(|until| self.elapsed() > until)
    }

    /// Nothing is left to do here but to `wait` for the work [beside](Self::beside), so nothing is more urgent than that any
    /// more. When it was given up there is no result: whoever could not go on can have left something out. Else it counts
    /// here, too, from now on whether that has listed all files.
    pub fn join<T>(&self, beside: &Self, wait: impl FnOnce() -> T) -> Option<T> {
        beside.set_followed(!self.ends_with_question());
        beside.bounds.set_urgent();
        let result = wait();
        if beside.bounds.is_left() {
            return None;
        }
        if beside.is_listed() {
            self.has_listed.store(true, Ordering::Relaxed);
        }
        Some(result)
    }

    pub fn root(&self) -> &Root {
        &self.root
    }

    pub fn limits(&self) -> Limits {
        self.bounds.limits()
    }

    /// Other limits from here on. The time still counts from the question.
    pub fn set_limits(&self, limits: Limits) {
        self.bounds.set_limits(limits);
    }

    /// The question has waited for so long before this process got it. That is part of its time.
    pub fn has_waited(&self, before: Duration) {
        self.bounds.add_time(before);
    }

    /// Looks after this process itself, as after the programs that it starts. For a process that answers
    /// only this question, on its standard output: when nobody reads that any more, because the caller was
    /// killed, the question is over. This counts until [`set_answered`](Self::set_answered).
    ///
    /// `stop` gets the reason when the process goes on for a second after its end, because some work in it
    /// never asks [`check`](Self::check), and has to end it. When it takes too much memory, `stop` is called at once.
    pub fn guard(&self, stop: impl FnOnce(Refusal) + Send + 'static) {
        self.ends_with_question.store(true, Ordering::Relaxed);
        guard::guard(self.bounds.clone(), self.programs.clone(), stop);
    }

    /// Does this process end after what works now? Then the system takes back its memory at once, and nobody has to take
    /// apart what lies in it. For that it has to answer only this question, and nothing else may
    /// [follow](Self::set_followed).
    pub fn ends_with_question(&self) -> bool {
        self.ends_with_question.load(Ordering::Relaxed) && !self.is_followed.load(Ordering::Relaxed)
    }

    /// Is another engine asked for this question after the next one? Then the next one has to give its memory back when it
    /// is done, because both count towards the same limit.
    pub fn set_followed(&self, is_followed: bool) {
        self.is_followed.store(is_followed, Ordering::Relaxed);
    }

    /// There is an answer, and it is written now. From here on the caller can go: writing fails when nobody
    /// reads, and what is left to do afterwards goes on.
    pub fn set_answered(&self) {
        self.bounds.set_answered();
    }

    /// The caller waits only so long for a reply, counted from the question on. When there is no answer by
    /// then, the question is over. If its work is [lasting](Self::set_lasting) it goes on all the same, and
    /// `say` gets the refusal for the caller.
    pub fn answer_within(&self, patience: Duration, say: impl FnOnce(Refusal) + Send + 'static) {
        let (bounds, programs) = (self.bounds.clone(), self.programs.clone());
        guard::answer_within(patience, bounds, programs, say);
    }

    /// What is worked out from here on lasts, because a program keeps it for the next question. `what` says
    /// what that is, for a caller who cannot wait for it.
    pub fn set_lasting(&self, what: &'static str) {
        self.bounds.set_lasting(what);
    }

    pub fn tools(&self) -> &Tools {
        &self.tools
    }

    /// Where a program lies that OMA brings along.
    ///
    /// # Errors
    /// It is not installed.
    pub fn tool(&self, tool: Tool) -> Result<PathBuf, Refusal> {
        self.tools.find(tool)
    }

    /// How long ago the question began, with the time that it has [waited](Self::has_waited).
    pub fn elapsed(&self) -> Duration {
        self.bounds.elapsed()
    }

    /// May the question go on? Work that takes long inside of oma-code asks this now and then.
    ///
    /// # Errors
    /// Its time is over, a program of it was ended at a limit, or nobody reads the answer any more.
    pub fn check(&self) -> Result<(), Refusal> {
        self.bounds.check()
    }

    /// Why a program of this question was ended before it was done. What an engine says then can lack
    /// something without the engine knowing.
    pub fn over(&self) -> Option<Refusal> {
        self.bounds.over()
    }

    /// The text of a file. It is read from the disk once for a question, and everybody gets the same.
    ///
    /// # Errors
    /// The file does not exist or cannot be read. This, too, stays as it was found first.
    pub fn read(&self, path: &ProjectPath) -> Result<Arc<SourceText>, Unread> {
        self.texts.read(&self.root, path)
    }

    /// Reads files for somebody who goes on without this.
    pub fn reader(&self) -> Reader {
        Reader {
            root: self.root.clone(),
            texts: self.texts.clone(),
            listed: self.listed.clone(),
            part: self.part.clone(),
        }
    }

    /// Reads files one after the other, by several threads, and does not keep them.
    pub(crate) fn bytes_of(
        &self,
        files: &[ProjectPath],
    ) -> impl Fn(&ProjectPath) -> Result<Vec<u8>, Unread> {
        self.texts.expect(files.len());
        |path| self.texts.bytes(&self.root, path, Vec::new())
    }

    /// The text of a file outside of the project, like one of a package or an SDK, given by its absolute
    /// path. Only for paths that an engine has found itself: one from the question never comes here.
    ///
    /// # Errors
    /// The file does not exist or cannot be read.
    pub fn read_outside(&self, path: &Path) -> Result<Arc<SourceText>, Refusal> {
        let key = path.to_path_buf();
        if let Some(known) = self.outside.known(&key) {
            return known;
        }
        if let Some(inside) = self.root.relative(path) {
            return self.read(&inside).map_err(Refusal::from);
        }
        self.outside.get(&key, || {
            let bytes = from_disk(path, &path.to_string_lossy(), Vec::new())?;
            Ok(Arc::new(SourceText::from_bytes(bytes)))
        })
    }

    /// From now on this is the text of a file outside of the project, unless somebody has read it before. For a
    /// compiler that has the library of its language in it: what an answer shows of that is what the compiler has read.
    pub fn set_outside(&self, path: &Path, text: &str) {
        let text = || Ok(Arc::new(SourceText::new(text)));
        // Whoever asks for the file gets it, or why there is none.
        let _ = self.outside.get(&path.to_path_buf(), text);
    }

    /// Which of these files were written or removed since the question began. This is for programs that read
    /// the disk themselves: what they say can mix two states of a project, so these files are open.
    pub fn changed(&self, files: &[ProjectPath]) -> Vec<Open> {
        let now = SystemTime::now();
        let since = |path: &ProjectPath| {
            let file = self.root.absolute(path).metadata();
            match file.and_then(|file| file.modified()) {
                // Some files say that they come from the future. That is no change.
                Ok(written) => self.began <= written && written <= now,
                Err(_) => true,
            }
        };
        let changed = parallel(files, |_, path| since(path));
        let changed = files.iter().zip(changed).filter(|(_, changed)| *changed);
        let open = changed.map(|(path, _)| {
            let message = format!("{path} changed while the question was answered");
            Open::file(path.clone(), Why::Changed, message)
        });
        open.collect()
    }

    /// All files of the project in the order of their paths, not only those with code: what Git tracks, also
    /// when a rule ignores it, and what Git would add. Folders that cannot be listed are open.
    ///
    /// Beyond these it has files that Git ignores and TypeScript reads all the same, `*.d.ts` and
    /// `tsconfig.json`, also as a link; [`is_ignored`](Self::is_ignored) tells them from the others.
    /// Packages in `node_modules` are not listed. Like every file of the project they can be read.
    ///
    /// # Errors
    /// The question is over.
    pub fn files(&self) -> Answer<Vec<ProjectPath>> {
        let ignored = self.ignored()?;
        Ok(self.unignored_files()?.map(|mut files| {
            files::add(&mut files, ignored.to_vec());
            files
        }))
    }

    /// The same without anything that Git ignores. That saves the way through the folders with what was built, which can
    /// be more than all others.
    ///
    /// # Errors
    /// The question is over.
    pub fn unignored_files(&self) -> Answer<Vec<ProjectPath>> {
        let listed = self.listed()?;
        Ok(Found::new(listed.files.clone(), listed.open.clone()))
    }

    /// Somebody is going from file to file and has no list of them. In a large repository these can be thousands, and then a
    /// thread looks for their texts at once, where that takes less time than to open them.
    pub fn expect_a_walk(&self) {
        let Unlisted {
            worth, is_begun, ..
        } = &self.texts.unlisted;
        let worth = || *worth.get_or_init(|| Packs::worth(self.root.path()));
        if OPENS_SLOWLY
            && worth().is_some_and(|worth| worth >= LARGE)
            && !is_begun.swap(true, Ordering::Relaxed)
        {
            self.texts.look_for_packs(&self.root);
        }
    }

    /// See [`Texts::tracked`].
    pub(crate) fn tracked(&self) -> Option<&Arc<Tracked>> {
        self.texts.tracked(self.root.path())
    }

    /// What lies in a folder, by its path from the top of the worktree on, when somebody has come by it.
    pub(crate) fn seen_in(&self, folder: &str) -> Inside {
        self.texts.unlisted.states()?.seen_in(folder)
    }

    /// What Git tracks in the project, for a question that needs no list of all files. That costs a small part of such a list,
    /// and only once for a question. A repository that lies in another one, which knows nothing of it, counts only when one of
    /// the files `near` lies in it. Nothing without a repository, or when nobody can read its index.
    pub fn index(&self, near: &[ProjectPath]) -> Option<Arc<Index>> {
        let index = self.index.get_or_init(|| Index::of(self).map(Arc::new));
        index.clone()?.with_those_around(self, near)
    }

    /// Those of [`unignored_files`](Self::unignored_files) that have one of these names, for a question about the files `near`.
    /// Nobody looks into every folder for that, as long as nobody needs the list for something else.
    ///
    /// What somebody has added to Git is found wherever it lies. The others are found in the folders above the files `near`,
    /// above and beside each file with such a name, and in every folder there in which Git tracks nothing. So only one is
    /// missing that nobody has added, in a folder with files that somebody has added, far from all of these.
    ///
    /// # Errors
    /// The question is over.
    pub fn named(&self, names: &[&str], near: &[ProjectPath]) -> Answer<Vec<ProjectPath>> {
        if !self.is_listed()
            && let Some(found) = named::named(self, names, near)?
        {
            return Ok(found);
        }
        self.files_that(|path| path.is_called(names))
    }

    /// Those of [`unignored_files`](Self::unignored_files) that lie in this folder. Nobody looks into others for that, as long
    /// as nobody needs the list for something else.
    ///
    /// # Errors
    /// The question is over.
    pub fn files_in(&self, folder: &ProjectPath) -> Answer<Vec<ProjectPath>> {
        if !self.is_listed()
            && !folder.is_root()
            && let Some(found) = named::files_in(self, folder.as_str())?
        {
            return Ok(found);
        }
        self.files_that(|path| path.is_within(folder))
    }

    /// Is this one of [`unignored_files`](Self::unignored_files)? Nobody makes the list only for that.
    ///
    /// # Errors
    /// The question is over.
    pub fn lists(&self, path: &ProjectPath) -> Result<bool, Refusal> {
        if !self.is_listed()
            && let Some(is_listed) = named::lists(self, path.as_str())?
        {
            return Ok(is_listed);
        }
        Ok(self.listed()?.files.binary_search(path).is_ok())
    }

    /// Has something in this question needed the list of all files so far? For a small question that is most of its time.
    pub fn is_listed(&self) -> bool {
        self.has_listed.load(Ordering::Relaxed)
    }

    /// Those of [`unignored_files`](Self::unignored_files) for which this holds.
    ///
    /// # Errors
    /// The question is over.
    pub fn files_that(&self, is_it: impl Fn(&ProjectPath) -> bool) -> Answer<Vec<ProjectPath>> {
        let listed = self.listed()?;
        let files = listed.files.iter().filter(|path| is_it(path));
        Ok(Found::new(files.cloned().collect(), listed.open.clone()))
    }

    /// Is this one of the files in [`files`](Self::files) that Git ignores?
    pub fn is_ignored(&self, path: &ProjectPath) -> bool {
        self.ignored()
            .is_ok_and(|ignored| ignored.binary_search(path).is_ok())
    }

    fn ignored(&self) -> Result<&[ProjectPath], Refusal> {
        let ignored = self.once(&self.ignored, || files::ignored(self, self.listed()?))?;
        Ok(ignored)
    }

    fn once<'o, T>(
        &self,
        once: &'o Once<T>,
        find: impl FnOnce() -> Result<T, Refusal>,
    ) -> Result<&'o T, Refusal> {
        let known = |found: &'o Result<T, Refusal>| found.as_ref().map_err(Clone::clone);
        if let Some(found) = once.found.get() {
            return known(found);
        }
        let _turn = once.turn.lock().unwrap_or_else(PoisonError::into_inner);
        // Somebody else can have found it meanwhile.
        if let Some(found) = once.found.get() {
            return known(found);
        }
        match find() {
            // The question goes on without this work, and whoever needs it next looks for it once more.
            Err(refusal) if self.bounds.is_left() => Err(refusal),
            found => known(once.found.get_or_init(|| found)),
        }
    }

    pub(crate) fn listed(&self) -> Result<&Listed, Refusal> {
        self.listed_for(None)
    }

    /// The same for somebody who reads all files of a language `next`.
    fn listed_for(&self, next: Option<Language>) -> Result<&Listed, Refusal> {
        let listed = self.once(&self.listed, || {
            let mut listed = files::list(self, &[], false, next)?;
            if let Some(packs) = listed.packs.take() {
                let _ = self.texts.packs.set(packs);
            }
            Ok(listed)
        });
        self.has_listed.store(true, Ordering::Relaxed);
        listed
    }

    /// Those of [`files`](Self::files) that lie at these places, and some that lie on the way there. A place is a file, or a
    /// folder with everything in it, and nothing has to be there. Nobody looks into the rest of the project.
    ///
    /// Nothing when somebody has listed all files already, or when that costs hardly more: for many places, and where most
    /// files lie.
    ///
    /// # Errors
    /// The question is over.
    pub fn files_at(
        &self,
        places: &[ProjectPath],
    ) -> Result<Option<Found<Vec<ProjectPath>>>, Refusal> {
        let is_known = self.is_listed() || places.len() > MOST_PLACES;
        if is_known || places.iter().any(ProjectPath::is_root) {
            return Ok(None);
        }
        let mut there = Vec::with_capacity(places.len());
        for place in places {
            match self.root.locate(place.as_str()) {
                Ok(place) => there.push(place),
                // A link that leads out of the project is no part of it.
                Err(refusal)
                    if [Reason::NoSuchFile, Reason::OutsideProject].contains(&refusal.reason) => {}
                Err(_) => return Ok(None),
            }
        }
        if there.is_empty() {
            return Ok(Some(Found::new(Vec::new(), Vec::new())));
        }
        let listed = files::list_at(self, &there)?;
        let files = listed.map(|listed| self.files_of(self.with_packs(listed)));
        files.transpose()
    }

    /// What a list of a part of the project has, together with what Git ignores there.
    fn files_of(&self, listed: Listed) -> Answer<Vec<ProjectPath>> {
        let mut files = listed.files.clone();
        files::add(&mut files, files::ignored(self, &listed)?);
        let found = Found::new(files, listed.open.clone());
        // Hardly any question has two of these.
        let _ = self.part.set(listed);
        Ok(found)
    }

    /// See [`files::list`].
    pub(crate) fn list(&self, within: &[ProjectPath], everything: bool) -> Result<Listed, Refusal> {
        Ok(self.with_packs(files::list(self, within, everything, None)?))
    }

    /// Whoever reads files gets their texts out of these packs from now on.
    fn with_packs(&self, mut listed: Listed) -> Listed {
        if let Some(packs) = listed.packs.take() {
            // Hardly any question has two of these, and what the first one says stays right.
            let _ = self.texts.packs_of_part.set(packs);
        }
        listed
    }

    /// One pass over all files of a language. `look` gets each text and says what it found there, if
    /// anything; it runs for several files at once. The results have the order of the paths. A file that
    /// cannot be read is open.
    ///
    /// Where `look` finds something the text is kept, and [`read`](Self::read) gives the same one later. The
    /// others are not: all texts of a large project would take more memory than everything else here.
    ///
    /// # Errors
    /// The question is over.
    pub fn scan<T: Send>(
        &self,
        language: Language,
        look: impl Fn(&ProjectPath, &SourceText) -> Option<T> + Sync,
    ) -> Answer<Vec<(ProjectPath, T)>> {
        let listed = self.listed_for(Some(language))?;
        let ignored = match language {
            Language::TypeScript => self.ignored()?,
            // No other language reads what Git ignores.
            Language::Python | Language::Dart => &[],
        };
        let [mut files, more] = [&listed.files, ignored].map(|files| {
            let files = files.iter();
            let files = files.filter(|path| language.has(path));
            files.collect::<Vec<_>>()
        });
        files::add(&mut files, more);
        let files = Found::new(files, listed.open.clone());
        files.and_then(|files| self.scan_files(files, look, |_| true))
    }

    /// Nobody goes through all files any more for this question. When a process ends, the system takes back every page of a file
    /// that somebody has looked at, and after a large project everybody waits for that. So it begins now.
    pub fn has_seen_all(&self) {
        let texts = self.texts.clone();
        if cfg!(windows) && self.ends_with_question() && texts.all_packs().any(Packs::had_many) {
            // Without another thread it only takes longer.
            let _ = thread::Builder::new().spawn(move || texts.all_packs().for_each(Packs::leave));
        }
    }

    /// Like [`scan`](Self::scan), in the order of `files`. Every result of `look` is returned, but only
    /// results accepted by `keeps` cause the text to be saved for later reads. A text already saved
    /// stays the same. Reading a discarded text again can see a newer version on disk.
    ///
    /// # Errors
    /// The question is over.
    pub fn scan_files<T: Send>(
        &self,
        files: Vec<impl Borrow<ProjectPath> + Into<ProjectPath> + Sync>,
        look: impl Fn(&ProjectPath, &SourceText) -> Option<T> + Sync,
        keeps: impl Fn(&T) -> bool + Sync,
    ) -> Answer<Vec<(ProjectPath, T)>> {
        // Most files have nothing. A list of these would take more memory than what is found in the others.
        let seen = self.pass(&files, look, keeps, |number, seen| match seen {
            Ok(what) => what.map(|what| Ok((number, what))),
            // It was listed a moment ago and is gone now.
            Err(unread) if unread.reason == Reason::NoSuchFile => None,
            Err(unread) => Some(Err(unread)),
        })?;
        let (mut found, mut open) = (Vec::with_capacity(seen.len()), Vec::new());
        let mut files = files.into_iter().enumerate();
        for seen in seen {
            match seen {
                Ok((number, what)) => {
                    let path = files.find(|(at, _)| *at == number);
                    found.extend(path.map(|(_, path)| (path.into(), what)));
                }
                Err(unread) => open.push(unread.into()),
            }
        }
        Ok(Found::new(found, open))
    }

    /// The same for these files, in their order, whether the project lists them or not. A generator can have
    /// written more text into files that Git ignores than all the others have.
    ///
    /// # Errors
    /// The question is over.
    pub fn look_into<T: Send>(
        &self,
        files: &[ProjectPath],
        look: impl Fn(&ProjectPath, &SourceText) -> Option<T> + Sync,
    ) -> Result<Vec<Result<Option<T>, Unread>>, Refusal> {
        self.pass(files, look, |_| true, |_, seen| Some(seen))
    }

    /// One pass over files. `take` gets what [`look_at`](Self::look_at) has for each of them, by the number of the file, and
    /// says what stays of it.
    fn pass<T, R: Send>(
        &self,
        files: &[impl Borrow<ProjectPath> + Sync],
        look: impl Fn(&ProjectPath, &SourceText) -> Option<T> + Sync,
        keeps: impl Fn(&T) -> bool + Sync,
        take: impl Fn(usize, Result<Option<T>, Unread>) -> Option<R> + Sync,
    ) -> Result<Vec<R>, Refusal> {
        if self.is_too_late() {
            self.leave();
            self.check()?;
        }
        self.texts.expect(files.len());
        let seen = parallel_with(files, |room, number, path| {
            let path = path.borrow();
            match self.check() {
                Ok(()) => take(number, self.look_at(path, &look, &keeps, room)).map(Ok),
                Err(refusal) => Some(Err(refusal)),
            }
        });
        seen.into_iter().collect()
    }

    /// What `look` finds in a text, kept only when `keeps` accepts the result.
    fn look_at<T>(
        &self,
        path: &ProjectPath,
        look: impl Fn(&ProjectPath, &SourceText) -> Option<T>,
        keeps: impl Fn(&T) -> bool,
        room: &mut Vec<u8>,
    ) -> Result<Option<T>, Unread> {
        if let Some(text) = self.texts.known(path) {
            return text.map(|text| look(path, &text));
        }
        let bytes = self.texts.bytes(&self.root, path, std::mem::take(room))?;
        let mut text = SourceText::from_bytes(bytes);
        let found = look(path, &text);
        if !found.as_ref().is_some_and(keeps) {
            give_back(text, room);
            // A concurrent read may already have saved another version of this file.
            if found.is_some()
                && let Some(first) = self.texts.known(path)
            {
                return first.map(|first| look(path, &first));
            }
            return Ok(found);
        }
        text.shrink();
        let text = Arc::new(text);
        match self.texts.kept.get(path, || Ok(text.clone())) {
            Ok(first) if Arc::ptr_eq(&first, &text) => Ok(found),
            // Somebody else has read it in the meantime, and maybe another state of it.
            first => first.map(|first| look(path, &first)),
        }
    }

    /// The files of a language that have any of these names, each with the names it has. See [`Word`] for
    /// what counts: there can be files too many, but none too few.
    ///
    /// # Errors
    /// The question is over.
    pub fn files_with<'n>(
        &self,
        language: Language,
        names: &[&'n str],
    ) -> Answer<Vec<(ProjectPath, Vec<&'n str>)>> {
        let words: Vec<_> = names.iter().map(|name| Word::new(name, language)).collect();
        // In a file that is not readable as text everywhere, only names in ASCII can be found for sure.
        let sure = names.iter().all(|name| name.is_ascii());
        let looked = self.scan(language, |_, text| {
            let has = |(name, word): (&&'n str, &Word)| word.is_in(text.as_str()).then_some(*name);
            let has: Vec<_> = names.iter().zip(&words).filter_map(has).collect();
            let strange = !sure && !text.is_exact();
            (strange || !has.is_empty()).then_some((has, strange))
        })?;
        looked.and_then(|looked| {
            let strange = looked.iter().filter(|(_, (_, strange))| *strange);
            let open = strange.map(|(path, _)| {
                let message = format!("{path} is not in UTF-8, so names in it can be missing");
                Open::file(path.clone(), Why::Unread, message)
            });
            let open = open.collect();
            let named = looked.into_iter().map(|(path, (has, _))| (path, has));
            Ok(Found::new(
                named.filter(|(_, has)| !has.is_empty()).collect(),
                open,
            ))
        })
    }

    /// The line at a place, to show it. Nothing when it cannot be read.
    pub fn line(&self, path: &ProjectPath, at: Position) -> Option<Line> {
        Line::new(self.read(path).ok()?, at.line())
    }

    /// The same for a file outside of the project, see [`read_outside`](Self::read_outside).
    pub fn line_outside(&self, path: &Path, at: Position) -> Option<Line> {
        Line::new(self.read_outside(path).ok()?, at.line())
    }

    /// Starts a program for this question. It ends with its [`Process`](crate::Process), and also when this
    /// process ends in whatever way. At a limit of the question it is ended, and [`check`](Self::check) says
    /// at which. All of this holds for everything that the program starts, too.
    ///
    /// The command says what to run, with which arguments, folder and environment; the three standard
    /// streams are set here. `usual_mb` is the memory that the program normally needs. While other questions
    /// use too much of what all of them share, this waits.
    ///
    /// # Errors
    /// The question is over, or the program cannot be started.
    pub fn start(&self, command: Command, usual_mb: u32) -> Result<Started, Refusal> {
        self.programs.start(command, usual_mb, &self.bounds)
    }

    /// Memory for something large that this process does itself, as [`start`](Self::start) takes it for a program. It
    /// counts for others until it is dropped, and grows with what the whole process uses, see [`guard`](Self::guard).
    ///
    /// # Errors
    /// The question is over.
    pub fn work(&self, usual_mb: u32) -> Result<OwnWork, Refusal> {
        self.programs.work(usual_mb, &self.bounds)
    }

    /// The memory that all questions on this computer share.
    pub fn memory(&self) -> MemoryStatus {
        self.programs.memory()
    }

    /// Something that nobody has to wait for: it is done after the answer is out, in
    /// [`finish`](Self::finish). A program that it needs has to be moved into it. The limits of the question
    /// hold here as well, but its programs take nothing any more from the memory that all questions share. So
    /// only one process at a time does something afterwards, and the others leave it.
    pub fn afterwards(&self, work: impl FnOnce(&Self) + Send + 'static) {
        self.later.lock().push(Box::new(work));
    }

    /// The answer is out. Does what was left for this moment, and waits until every program is gone.
    pub fn finish(self) {
        let work = std::mem::take(&mut *self.later.lock());
        for work in work {
            if self.programs.may_stay() {
                work(&self);
            }
        }
        self.programs.wait();
        if self.ends_with_question.load(Ordering::Relaxed) {
            // To give back every path and every text one by one takes long after a large project, and the system does not
            // need that.
            std::mem::forget((self.texts, self.listed, self.ignored, self.index));
        }
    }
}

type Work = Box<dyn FnOnce(&Context) + Send>;

/// Work for the time after the answer.
#[derive(Default)]
struct Later(Mutex<Vec<Work>>);

impl Later {
    fn lock(&self) -> MutexGuard<'_, Vec<Work>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for Later {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} pieces of work", self.lock().len())
    }
}

fn from_disk(file: &Path, name: &str, mut room: Vec<u8>) -> Result<Vec<u8>, Refusal> {
    let failed = |error: std::io::Error| match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => {
            Refusal::new(Reason::NoSuchFile, format!("there is no {name}"))
        }
        _ => Refusal::new(Reason::Unreadable, format!("cannot read {name}: {error}")),
    };
    let mut file = File::open(file).map_err(failed)?;
    if read_small(&mut file, &mut room).map_err(failed)? {
        return Ok(room);
    }
    let size = file.metadata().map_err(failed)?.len();
    if size > LARGEST_FILE {
        let megabytes = size / 1024 / 1024;
        let message = format!("{name} has {megabytes} MB and is not read");
        return Err(Refusal::new(Reason::Unreadable, message));
    }
    read_all(&mut file, size, room).map_err(failed)
}

/// Most files with code have less.
const SMALL: usize = 16 * 1024;

/// Whoever brings room from another file reads many of them, and to ask the system for the size of each would take longer than
/// to read it. This reads so much of a file as a small one has, and says whether that is all. Without room it reads nothing.
fn read_small(file: &mut impl Read, room: &mut Vec<u8>) -> std::io::Result<bool> {
    room.clear();
    if room.capacity() == 0 {
        return Ok(false);
    }
    room.reserve(SMALL);
    file.take(SMALL as u64).read_to_end(room)?;
    Ok(room.len() < SMALL)
}

/// Reads to the end, behind what is there already. The size of all of it is only what is expected, because somebody can write
/// just now.
fn read_all(file: &mut impl Read, size: u64, mut bytes: Vec<u8>) -> std::io::Result<Vec<u8>> {
    let (begin, size) = (bytes.len(), usize::try_from(size).unwrap_or_default());
    // With room for one byte more the end shows at once, without another call of the system.
    bytes.resize(size.max(begin) + 1, 0);
    let length = file.read(&mut bytes[begin..]);
    bytes.truncate(begin + *length.as_ref().unwrap_or(&0));
    if !length.is_ok_and(|length| begin + length == size) {
        // An error that lasts comes again.
        file.read_to_end(&mut bytes)?;
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Project;

    fn path(text: &str) -> ProjectPath {
        ProjectPath::new(text).unwrap()
    }

    /// Git has everything in one pack.
    #[cfg(any(target_os = "macos", windows))]
    fn packed(files: &[(&str, &str)]) -> Project {
        let project = Project::new(files);
        let commit = "commit -q --no-verify --no-gpg-sign -m a";
        for arguments in ["init -q", "add .", commit, "repack -adq"] {
            crate::testing::git(&project, "", arguments);
        }
        project
    }

    /// To say what is wrong in one folder, somebody can need all files of the project. And the compiler goes from file to file
    /// before anybody has listed one.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn texts_that_nobody_has_to_open() {
        let files = [path("a/b.ts"), path("c.ts")];
        let project = packed(&[("a/b.ts", "one"), ("c.ts", "two")]);
        let found = |listed: Option<&str>, is_slow: bool| {
            let context = project.context();
            match listed {
                None => {}
                Some("") => {
                    context.listed().unwrap();
                }
                Some(folder) => {
                    context.list(&[path(folder)], false).unwrap();
                }
            }
            let texts = &context.texts;
            if is_slow {
                texts.waited(project.root(), Duration::from_secs(1));
                assert!(texts.unlisted.packs.wait().is_some());
            }
            texts.expect(1000);
            let mut text = Vec::new();
            let texts = files.each_ref().map(|file| {
                let found = texts.unpack(file, &mut text);
                found.map(|()| String::from_utf8(text.clone()).unwrap())
            });
            texts.map(Option::unwrap_or_default)
        };
        assert_eq!(found(None, false), ["", ""]);
        assert_eq!(found(None, true), ["one", "two"]);
        assert_eq!(found(Some("a"), false), ["one", ""]);
        assert_eq!(found(Some("a"), true), ["one", "two"]);
        assert_eq!(found(Some(""), false), ["one", "two"]);
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn a_folder_stays_as_somebody_has_seen_it() {
        let project = packed(&[("a/b.ts", ""), ("c.ts", ""), ("d/e.ts", "")]);
        let context = project.context();
        let names = |folder| context.reader().names_in(&path(folder));
        // With so few files nobody looks for the packs before it is time.
        context.expect_a_walk();
        assert!(!context.texts.unlisted.is_begun.load(Ordering::Relaxed));
        assert_eq!(names("a"), None);
        let second = Duration::from_secs(1);
        context.texts.waited(project.root(), second);
        assert!(context.texts.unlisted.packs.wait().is_some());
        assert_eq!(names("a"), Some(vec![("b.ts".to_owned(), false)]));
        for file in ["a/new.ts", "d/new.ts"] {
            project.write(file, "");
        }
        let listed = context.listed().unwrap().files.iter();
        let listed: Vec<_> = listed.map(ProjectPath::as_str).collect();
        assert_eq!(listed, ["a/b.ts", "c.ts", "d/e.ts", "d/new.ts"]);
    }

    #[test]
    fn when_files_come_slowly() {
        let micros = Duration::from_micros;
        let begins_after = |times: &[u64], worth: Option<Duration>| {
            let unlisted = Unlisted::default();
            let mut times = times.iter().cycle().take(100_000);
            let first = times.position(|time| unlisted.is_time(micros(*time), || worth));
            assert!(times.all(|time| !unlisted.is_time(micros(*time), || worth)));
            first.map(|before| before + 1)
        };
        let worth = Some(micros(20_000));
        assert_eq!(begins_after(&[2_200], worth), Some(10));
        assert_eq!(begins_after(&[2_200], Some(micros(0))), Some(3));
        assert_eq!(begins_after(&[2_200], None), None);
        // Now and then each takes long.
        assert_eq!(
            begins_after(&[100, 80, 90, 700, 60, 100, 70, 90], worth),
            None
        );
        assert_eq!(begins_after(&[100_000], worth), Some(1));
        assert_eq!(begins_after(&[u64::MAX], worth), Some(1));
    }

    #[test]
    fn a_question_sees_one_state_of_a_file() {
        let project = Project::new(&[("a.ts", "one")]);
        let context = project.context();
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "one");
        assert_eq!(
            context.read(&path("b.ts")).unwrap_err().reason,
            Reason::NoSuchFile
        );
        project.write("a.ts", "two");
        project.write("b.ts", "new");
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "one");
        assert!(context.read(&path("b.ts")).is_err());
        let next = project.context();
        assert_eq!(next.read(&path("a.ts")).unwrap().as_str(), "two");
        let line = next.line(&path("a.ts"), Position::START);
        assert_eq!(line.as_deref(), Some("two"));
        assert_eq!(next.read(&path("b.ts")).unwrap().as_str(), "new");
    }

    #[test]
    fn work_beside_the_question() {
        let project = Project::new(&[("a.ts", "one")]);
        let context = project.context();
        // Nobody inherits that somebody else gave up the list.
        let left = context.beside(Duration::MAX);
        left.leave();
        assert!(left.files().is_err());
        let beside = context.beside(Duration::MAX);
        assert!(beside.files().is_ok());
        assert_eq!(beside.read(&path("a.ts")).unwrap().as_str(), "one");
        project.write("a.ts", "two");
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "one");
        assert!(beside.is_listed() && !context.is_listed());
        assert_eq!(context.join(&beside, || context.is_listed()), Some(false));
        assert!(context.is_listed());

        // Nobody can use what comes out after somebody could not read a file.
        let late = context.beside(Duration::ZERO);
        let look = |context: &Context| context.look_into(&[path("a.ts")], |_, _| Some(()));
        assert!(look(&late).is_err() && look(&context).is_ok());
        assert_eq!(context.join(&late, || "found"), None);
    }

    /// In a built file a line can be as long as the file, and an answer can have hundreds of places in it.
    #[test]
    fn places_in_one_line_share_its_text() {
        let project = Project::new(&[("a.js", "one(two)\nthree")]);
        let context = project.context();
        let line = |line, column| {
            let at = Position::new(line, column).unwrap();
            context.line(&path("a.js"), at).unwrap()
        };
        let (one, two) = (line(1, 1), line(1, 5));
        assert_eq!((&*one, &*line(2, 1)), ("one(two)", "three"));
        assert_eq!(one.as_ptr(), two.as_ptr());
    }

    #[test]
    fn a_file_that_changes_during_the_question() {
        let project = Project::new(&[("a.ts", ""), ("b.ts", ""), ("c.ts", ""), ("d.ts", "")]);
        let stamp = |name: &str, time: SystemTime| {
            let file = project.root().path().join(name);
            let file = std::fs::File::options().write(true).open(file).unwrap();
            file.set_modified(time).unwrap();
        };
        let hour = Duration::from_secs(3600);
        stamp("a.ts", SystemTime::now() - hour);
        stamp("d.ts", SystemTime::now() + hour);
        let context = project.context();
        stamp("b.ts", context.began);
        std::fs::remove_file(project.root().path().join("c.ts")).unwrap();
        let files = ["a.ts", "b.ts", "c.ts", "d.ts"].map(path);
        let changed = context.changed(&files);
        let names: Vec<_> = changed.iter().map(|open| open.path.as_str()).collect();
        assert_eq!(names, ["b.ts", "c.ts"]);
        assert_eq!(changed[0].why, Why::Changed);
    }

    #[test]
    fn work_for_later() {
        let project = Project::new(&[]);
        let context = project.context();
        let (tell, told) = std::sync::mpsc::channel();
        context.afterwards(move |context| tell.send(context.check()).unwrap());
        assert!(told.try_recv().is_err());
        context.finish();
        assert_eq!(told.recv(), Ok(Ok(())));
    }

    #[test]
    fn a_file_can_have_another_size_than_expected() {
        let text = b"one two three".as_slice();
        for expected in [0, 5, text.len(), 100] {
            let expected = expected as u64;
            assert_eq!(read_all(&mut { text }, expected, Vec::new()).unwrap(), text);
            let mut parts = text[..4].chain(&text[4..]);
            assert_eq!(read_all(&mut parts, expected, Vec::new()).unwrap(), text);
            let begin = text[..4].to_vec();
            assert_eq!(read_all(&mut &text[4..], expected, begin).unwrap(), text);
        }
        assert_eq!(read_all(&mut std::io::empty(), 0, Vec::new()).unwrap(), b"");
    }

    #[test]
    fn a_file_in_the_room_of_another_one() {
        for size in [0, 5, SMALL - 1, SMALL, SMALL + 1, 3 * SMALL] {
            let text = vec![b'a'; size];
            for mut room in [Vec::new(), vec![7; 9], vec![7; 2 * SMALL]] {
                let has_room = !room.is_empty();
                let mut file = text.as_slice();
                let is_all = read_small(&mut file, &mut room).unwrap();
                assert_eq!(is_all, has_room && size < SMALL);
                if !is_all {
                    room = read_all(&mut file, size as u64, room).unwrap();
                }
                assert_eq!(room, text);
            }
        }
    }

    #[test]
    fn a_folder_is_no_text() {
        let project = Project::new(&[("src/a.ts", "")]);
        let unread = project.context().read(&path("src")).unwrap_err();
        assert_eq!(unread.reason, Reason::Unreadable);
        assert_eq!(Open::from(unread).why, Why::Unread);
    }

    #[test]
    fn a_file_outside_of_the_project() {
        let project = Project::new(&[("app/a.ts", "in"), ("sdk/b.ts", "out")]);
        let folder = project.root().path().to_path_buf();
        let context = project.context_in(Root::open(&folder.join("app")).unwrap());
        let outside = folder.join("sdk/b.ts");
        assert_eq!(context.read_outside(&outside).unwrap().as_str(), "out");
        project.write("sdk/b.ts", "new");
        assert_eq!(context.read_outside(&outside).unwrap().as_str(), "out");
        let inside = context.read_outside(&folder.join("app/a.ts")).unwrap();
        assert!(Arc::ptr_eq(&inside, &context.read(&path("a.ts")).unwrap()));
        let refusal = context.read_outside(&folder.join("sdk/c.ts")).unwrap_err();
        assert_eq!(refusal.reason, Reason::NoSuchFile);
    }

    #[test]
    fn one_pass_over_a_language() {
        let project = Project::new(&[
            ("b.py", "total = 1"),
            ("a/c.pyi", "total: int"),
            ("a/d.py", "subtotal = 1"),
            ("e.ts", "total"),
        ]);
        let context = project.context();
        let lengths = context.scan(Language::Python, |path, text| {
            (path.name() != "b.py").then(|| text.as_str().len())
        });
        let Ok(Found::Complete(lengths)) = lengths else {
            panic!("every file can be read");
        };
        assert_eq!(
            lengths.items(),
            &[(path("a/c.pyi"), 10), (path("a/d.py"), 12)]
        );

        let found = context.files_with(Language::Python, &["subtotal", "total", "int"]);
        let Ok(Found::Complete(found)) = found else {
            panic!("every file can be read");
        };
        let expected = [
            (path("a/c.pyi"), vec!["total", "int"]),
            (path("a/d.py"), vec!["subtotal"]),
            (path("b.py"), vec!["total"]),
        ];
        assert_eq!(found.items(), &expected);
    }

    #[test]
    fn a_pass_keeps_only_texts_with_something_in_them() {
        let project = Project::new(&[("a.ts", "total"), ("b.ts", "one"), ("c.ts", "")]);
        let context = project.context();
        assert_eq!(context.read(&path("b.ts")).unwrap().as_str(), "one");
        project.write("b.ts", "total");
        let find = || {
            let found = context.files_with(Language::TypeScript, &["total"]);
            let Ok(Found::Complete(found)) = found else {
                panic!("every file can be read");
            };
            found.items().to_vec()
        };
        assert_eq!(find(), [(path("a.ts"), vec!["total"])]);
        assert!(context.texts.known(&path("c.ts")).is_none());
        // Places in it are known by now, so it stays as it was.
        project.write("a.ts", "sub total");
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "total");
        assert_eq!(find(), [(path("a.ts"), vec!["total"])]);
    }

    #[test]
    fn a_look_into_files_that_nobody_lists() {
        let project = Project::new(&[("a.ts", "total"), ("made/b.ts", "total"), ("made/c.ts", "")]);
        project.write(".gitignore", "made/");
        let context = project.context();
        let files = ["made/c.ts", "made/d.ts", "made/b.ts"].map(path);
        let looked = context.look_into(&files, |_, text| {
            text.as_str().contains("total").then(|| text.as_str().len())
        });
        let [empty, missing, found] = &looked.unwrap()[..] else {
            panic!("there is one result for each file");
        };
        assert_eq!((empty, found), (&Ok(None), &Ok(Some(5))));
        let reason = missing.as_ref().map_err(|unread| unread.reason);
        assert_eq!(reason, Err(Reason::NoSuchFile));
        assert!(context.texts.known(&files[0]).is_none());
        assert!(context.texts.known(&files[2]).is_some());
        let late = project.context_with(Limits {
            time: Duration::ZERO,
            ..Limits::default()
        });
        let refusal = late.look_into(&files, |_, _| Some(())).unwrap_err();
        assert_eq!(refusal.reason, Reason::TimeLimit);
    }

    #[test]
    fn a_pass_keeps_only_what_is_needed_again() {
        let project = Project::new(&[
            ("a.ts", "one, two"),
            ("b.py", "\u{feff}two = 1"),
            ("c.md", "two and three"),
            ("d.md", ""),
            ("e.ts", "none"),
        ]);
        let context = project.context();
        let files = ["a.ts", "b.py", "c.md", "d.md", "e.ts", "gone.ts"].map(path);
        let looked = context.scan_files(
            files.to_vec(),
            |path, text| (path.name() != "e.ts").then(|| text.as_str().to_owned()),
            |text| text.contains("one"),
        );
        let Ok(Found::Complete(looked)) = looked else {
            panic!("every file can be read");
        };
        // Each text is whole, whatever the memory held before.
        let expected = [
            ("a.ts", "one, two"),
            ("b.py", "two = 1"),
            ("c.md", "two and three"),
            ("d.md", ""),
        ];
        let expected = expected.map(|(file, text)| (path(file), text.to_owned()));
        assert_eq!(looked.items(), &expected);
        let kept = files.map(|path| context.texts.known(&path).is_some());
        assert_eq!(kept, [true, false, false, false, false, false]);
        project.write("a.ts", "new");
        assert_eq!(context.read(&path("a.ts")).unwrap().as_str(), "one, two");
        project.write("c.md", "four");
        assert_eq!(context.read(&path("c.md")).unwrap().as_str(), "four");
    }

    #[test]
    fn a_text_that_nobody_needs_afterwards() {
        let project = Project::new(&[("a.ts", "one"), ("b.ts", "more than one")]);
        let context = project.context();
        let (reader, mut room) = (context.reader(), Vec::new());
        let mut look = |file| {
            let text = reader.look(&path(file), &mut room, |text| text.as_str().to_owned());
            text.map_err(|unread| unread.reason)
        };
        assert_eq!(look("b.ts").unwrap(), "more than one");
        // Each text is whole, whatever the memory held before.
        assert_eq!(look("a.ts").unwrap(), "one");
        assert_eq!(look("gone.ts"), Err(Reason::NoSuchFile));
        assert!(context.texts.known(&path("a.ts")).is_none());
        // One that somebody has read stays as it was.
        context.read(&path("a.ts")).unwrap();
        project.write("a.ts", "new");
        assert_eq!(look("a.ts").unwrap(), "one");
    }

    #[test]
    fn a_file_that_changes_during_a_pass() {
        for keep in [true, false] {
            let project = Project::new(&[("a.ts", "old")]);
            let context = project.context();
            let looked = context.scan_files(
                vec![path("a.ts")],
                |path, text| {
                    if text.as_str() == "old" {
                        project.write("a.ts", "new");
                        context.read(path).unwrap();
                    }
                    Some(text.as_str().to_owned())
                },
                |_| keep,
            );
            let Ok(Found::Complete(looked)) = looked else {
                panic!("the file can be read");
            };
            // What was found and what is read later belong together.
            assert_eq!(looked.items(), &[(path("a.ts"), "new".to_owned())]);
        }
    }

    #[test]
    fn only_a_guarded_process_ends_with_its_question() {
        let project = Project::new(&[]);
        let context = project.context();
        assert!(!context.ends_with_question());
        context.guard(drop);
        assert!(context.ends_with_question());
        // Not as long as something else follows.
        context.set_followed(true);
        assert!(!context.ends_with_question());
        context.set_followed(false);
        assert!(context.ends_with_question());
        // Nor with work beside it, until nothing else is left to do.
        let beside = context.beside(Duration::MAX);
        assert!(!beside.ends_with_question());
        let ends = context.join(&beside, || beside.ends_with_question());
        assert_eq!(ends, Some(true));
    }

    #[test]
    fn a_text_from_outside_that_is_known_already() {
        let project = Project::new(&[("lib/a.d.ts", "on the disk")]);
        let context = project.context();
        // It counts more than the disk, also when the folder lies in the project.
        for file in ["lib/a.d.ts", "gone/a.d.ts"] {
            let file = project.root().path().join(file);
            context.set_outside(&file, "built in");
            assert_eq!(context.read_outside(&file).unwrap().as_str(), "built in");
        }
    }

    #[test]
    fn who_reads_without_the_context_gets_the_same_texts() {
        let project = Project::new(&[("a.ts", "old"), ("b.ts", "old")]);
        let context = project.context();
        let first = context.read(&path("a.ts")).unwrap();
        project.write("a.ts", "new");
        let reader = context.reader();
        let reads = std::thread::spawn(move || {
            ["a.ts", "b.ts", "c.ts"].map(|name| reader.read(&path(name)))
        });
        let [a, b, c] = reads.join().unwrap();
        assert!(Arc::ptr_eq(&a.unwrap(), &first));
        assert!(Arc::ptr_eq(
            &b.unwrap(),
            &context.read(&path("b.ts")).unwrap()
        ));
        assert_eq!(c.unwrap_err().reason, Reason::NoSuchFile);
    }

    #[test]
    fn names_in_a_file_of_another_encoding() {
        let project = Project::new(&[("a.py", "")]);
        let file = project.root().path().join("a.py");
        std::fs::write(file, b"gr\xF6\xDFe = total").unwrap();
        let ask = |name: &'static str| {
            project
                .context()
                .files_with(Language::Python, &[name])
                .unwrap()
        };
        assert!(matches!(ask("total"), Found::Complete(all) if all.items().len() == 1));
        assert!(
            matches!(ask("gr\u{f6}\u{df}e"), Found::Incomplete(some) if some.items().is_empty())
        );
    }

    #[test]
    fn a_question_can_be_over() {
        let project = Project::new(&[]);
        assert_eq!(project.context().check(), Ok(()));
        let late = project.context_with(Limits {
            time: Duration::ZERO,
            ..Limits::default()
        });
        assert_eq!(late.check().unwrap_err().reason, Reason::TimeLimit);
        let refusal = late.start(Command::new("nothing"), 1).err().unwrap();
        assert_eq!(refusal.reason, Reason::TimeLimit);
    }

    #[test]
    fn a_tool_that_is_not_there() {
        // Not the folder of `OMA_CODE_TOOLS`: there it can be.
        let project = Project::new(&[]);
        let tools = Tools::in_folder(project.root().path().join("tools"));
        let refusal = tools.find(Tool::Tsrs).unwrap_err();
        assert_eq!(refusal.reason, Reason::NotInstalled);
        let file = format!("tools/tsrs/tsrs{}", std::env::consts::EXE_SUFFIX);
        project.write(&file, "");
        assert_eq!(
            tools.find(Tool::Tsrs),
            Ok(project.root().absolute(&path(&file)))
        );
    }
}
