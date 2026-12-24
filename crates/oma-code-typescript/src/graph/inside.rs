//! Which files does a project have? Those that its config lists, and whatever one of them imports, at any
//! depth.
//!
//! Imports are followed as the compiler does it, by what this config says about paths: in another project the
//! same import can lead elsewhere. Only an import of a package of the repository leads to its source here,
//! whether the package is built or not.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal};

use super::{Form, Graph, Sort, Written, is_script, is_within, key};
use crate::config::Config;
use crate::disk::{bare, join};
use crate::statements::{Reader, Token};
use crate::ways::ENDINGS;

/// Projects by their config, and by whether only their own files count.
pub type Projects<T> = RefCell<HashMap<(Option<String>, bool), T>>;

/// What holds in a project without an import.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ambient {
    /// Files that declare something for everyone, ask for such files with `/// <reference`, or have only
    /// declarations.
    pub files: BTreeSet<ProjectPath>,
    /// Those of them that declare something for everyone.
    pub speaking: BTreeSet<ProjectPath>,
}

impl Graph<'_> {
    /// Does the project with this config have a file? Without `is_part` it has also the files that no config
    /// lists, when this is the nearest one, and what they import: a test knows what the setup of the tests
    /// brings. Files without any config are taken for one project, too.
    ///
    /// # Errors
    /// The question is over.
    pub fn has(
        &self,
        config: Option<&str>,
        is_part: bool,
        file: &ProjectPath,
    ) -> Result<bool, Refusal> {
        let number = self.files.binary_search(file);
        let inside = self.inside(config, is_part)?;
        Ok(number.is_ok_and(|number| inside[number]))
    }

    fn inside(&self, config: Option<&str>, is_part: bool) -> Result<Rc<[bool]>, Refusal> {
        let project = (config.map(str::to_owned), is_part);
        if let Some(known) = self.inside.borrow().get(&project) {
            return Ok(known.clone());
        }
        let inside: Rc<[_]> = Follower::new(self, config, is_part).follow()?.into();
        let mut all = self.inside.borrow_mut();
        all.insert(project, inside.clone());
        Ok(inside)
    }

    /// The configs of all projects that have one of these files. `leading` is what [`loading`](Self::loading)
    /// says about them.
    ///
    /// # Errors
    /// The question is over.
    pub fn projects(
        &self,
        files: &[ProjectPath],
        leading: &BTreeSet<ProjectPath>,
    ) -> Result<BTreeSet<Rc<str>>, Refusal> {
        // Hardly any project begins with a file that can lead to one of them, and that is quick to see.
        let begins = |config: &str| {
            let is_listed = |file| self.configs.contains(config, &self.disk.full(file));
            let named = Follower::new(self, Some(config), true).types();
            let is_named = |number: usize| leading.contains(&self.files[number]);
            leading.iter().any(is_listed) || named.into_iter().any(is_named)
        };
        let mut projects = BTreeSet::new();
        for config in self.configs.projects() {
            if begins(&config) && self.has_one(Some(&config), true, files)? {
                projects.insert(Rc::from(config));
            }
        }
        Ok(projects)
    }

    /// Does a project have one of these files? See [`has`](Self::has).
    ///
    /// # Errors
    /// The question is over.
    pub fn has_one(
        &self,
        config: Option<&str>,
        is_part: bool,
        files: &[ProjectPath],
    ) -> Result<bool, Refusal> {
        for file in files {
            if self.has(config, is_part, file)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What holds for this file without an import, because it is in the same project.
    ///
    /// # Errors
    /// The question is over.
    pub fn around(&self, file: &ProjectPath) -> Result<Rc<Ambient>, Refusal> {
        let config = self.configs.of(file);
        let is_part = self.has(config.as_deref(), true, file)?;
        let project = (config.as_deref().map(str::to_owned), is_part);
        if let Some(known) = self.around.borrow().get(&project) {
            return Ok(known.clone());
        }
        let inside = self.inside(config.as_deref(), is_part)?;
        let numbers = (0..inside.len()).filter(|number| inside[*number]);
        let files = numbers.map(|number| &self.files[number]);
        let files: BTreeSet<_> = files.filter(|file| self.ambient.contains(*file)).collect();
        let speaking = files.iter().filter(|file| self.speaks_for_everyone(file));
        let ambient = Rc::new(Ambient {
            speaking: speaking.copied().cloned().collect(),
            files: files.into_iter().cloned().collect(),
        });
        let mut around = self.around.borrow_mut();
        around.insert(project, ambient.clone());
        Ok(ambient)
    }

    /// The import paths that the compiler finds in a file, but for those in its comments.
    fn read(&self, number: usize) -> Rc<[Written]> {
        if let Some(known) = self.read.borrow().get(&number) {
            return known.clone();
        }
        let file = &self.files[number];
        let text = self.context.read(file).ok();
        let text = text.as_ref().map_or("", |text| text.as_str());
        let paths = imported(text, is_script(file.as_str())).into_iter();
        let written = paths.map(|path| match Written::new(path, file) {
            Written::Other(spec) => Written::Other(bare(&spec).to_owned()),
            written => written,
        });
        let written: Rc<[_]> = written.collect();
        let mut read = self.read.borrow_mut();
        read.insert(number, written.clone());
        written
    }
}

/// The paths of all imports in the code of a text. What stands in quotation marks is no code, except for what
/// is in `${}`.
fn imported(text: &str, is_script: bool) -> Vec<&str> {
    let mut read = Reader { text, at: 0 };
    let (mut found, mut before) = (Vec::new(), [Token::End; 6]);
    // For each `${` that is open: how many braces are open behind it.
    let mut open: Vec<u32> = Vec::new();
    loop {
        read.skip();
        let begin = read.at;
        let mut token = read.token();
        let goes_on = match (token, open.last_mut()) {
            (Token::End, _) => return found,
            (Token::Sign('}'), Some(0)) => open.pop().is_some(),
            (Token::Sign('}'), Some(open)) => {
                *open -= 1;
                false
            }
            (Token::Sign('{'), Some(open)) => {
                *open += 1;
                false
            }
            (Token::Sign('/'), _) if can_be_pattern(before[5]) => {
                read.at = begin + pattern(&text[begin..]);
                false
            }
            _ => text[begin..].starts_with('`'),
        };
        if goes_on {
            let (length, is_open) = long_text(&text[begin + 1..]);
            read.at = begin + 1 + length;
            token = Token::Text(text[begin + 1..read.at].trim_end_matches('`'));
            if is_open {
                open.push(0);
            }
        }
        if let Token::Text(path) = token
            && is_import(&before, is_script)
        {
            found.push(path);
        }
        before.rotate_left(1);
        before[5] = token;
    }
}

/// How long is a text in backticks up to its end, or up to the next `${`, with that? And is it that?
fn long_text(text: &str) -> (usize, bool) {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at..] {
            [b'\\', _, ..] => at += 2,
            [b'`', ..] => return (at + 1, false),
            [b'$', b'{', ..] => return (at + 2, true),
            _ => at += 1,
        }
    }
    (bytes.len(), false)
}

/// Does a `/` behind this token begin a regular expression? Elsewhere it divides, or it belongs to a tag.
fn can_be_pattern(before: Token) -> bool {
    let words = " await case delete do else in of return typeof void yield ";
    match before {
        Token::Word(word) => words.contains(&format!(" {word} ")),
        Token::Sign(sign) => !matches!(sign, ')' | ']' | '}' | '<'),
        Token::Text(_) => false,
        Token::End => true,
    }
}

/// How long is the regular expression at the beginning of a text? Only the `/` when it does not end in its line.
fn pattern(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut at, mut is_class) = (1, false);
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 1,
            b'[' => is_class = true,
            b']' => is_class = false,
            b'/' if !is_class => return at + 1,
            b'\n' => return 1,
            _ => {}
        }
        at += 1;
    }
    1
}

/// Does an import path come behind these tokens?
fn is_import(before: &[Token; 6], is_script: bool) -> bool {
    use Token::{Sign, Word};
    match before {
        [.., Word("from" | "import")]
        | [.., Word("import"), Sign('(')]
        | [
            ..,
            Word("import"),
            Word(_),
            Sign('='),
            Word("require"),
            Sign('('),
        ]
        | [
            Word("import"),
            Word("type"),
            Word(_),
            Sign('='),
            Word("require"),
            Sign('('),
        ] => true,
        [.., Word("require"), Sign('(')] => is_script,
        _ => false,
    }
}

/// Goes through one project.
struct Follower<'f, 'q> {
    graph: &'f Graph<'q>,
    path: Option<&'f str>,
    is_part: bool,
    config: Option<Rc<Config>>,
    /// What `moduleSuffixes` says, in the order in which the compiler tries it.
    suffixes: Vec<String>,
    /// Where import paths without a dot in front lead by what the config says about paths.
    by_config: HashMap<&'f str, Option<usize>>,
}

impl<'f, 'q> Follower<'f, 'q> {
    fn new(graph: &'f Graph<'q>, path: Option<&'f str>, is_part: bool) -> Self {
        let config = path.map(|path| graph.configs.read(path));
        let suffixes = config
            .iter()
            .flat_map(|config| config.texts("moduleSuffixes"));
        Self {
            graph,
            path,
            is_part,
            suffixes: suffixes.map(str::to_lowercase).collect(),
            config,
            by_config: HashMap::new(),
        }
    }

    /// For each file whether the project has it.
    fn follow(&mut self) -> Result<Vec<bool>, Refusal> {
        let graph = self.graph;
        let is_listed = |file| match self.path {
            Some(path) if self.is_part => graph.configs.contains(path, &graph.disk.full(file)),
            path => !self.is_part && graph.configs.has(path, file),
        };
        let mut inside: Vec<_> = graph.files.iter().map(is_listed).collect();
        for number in self.types() {
            inside[number] = true;
        }
        let all = 0..inside.len();
        let mut queue: Vec<_> = all.clone().filter(|number| inside[*number]).collect();
        let mut likely = Vec::new();
        loop {
            while let Some(number) = queue.pop() {
                graph.check()?;
                for (written, sort) in &graph.imports[number] {
                    match self.lead(number, written) {
                        Some(to) if inside[to] => {}
                        Some(to) if *sort == Sort::Likely => likely.push((number, written, to)),
                        Some(to) => {
                            inside[to] = true;
                            queue.push(to);
                        }
                        None => {}
                    }
                }
                // Nobody can say where this one leads.
                for folder in graph.unsure.get(&graph.files[number]).into_iter().flatten() {
                    for to in all.clone() {
                        if !inside[to] && is_within(folder, &graph.files[to]) {
                            inside[to] = true;
                            queue.push(to);
                        }
                    }
                }
            }
            // Only now, because by now the project has most of these files anyway.
            let Some((number, written, to)) = likely.pop() else {
                return Ok(inside);
            };
            if !inside[to] && graph.read(number).contains(written) {
                inside[to] = true;
                queue.push(to);
            }
        }
    }

    /// The files of the repository that come in by `types`.
    fn types(&self) -> Vec<usize> {
        let config = self.config.as_deref();
        let has_roots = config.is_some_and(|config| config.options().contains_key("typeRoots"));
        let found = config.into_iter().flat_map(|config| {
            config.types().filter_map(|name| match name {
                _ if has_roots => self.by_roots(name),
                name if name.starts_with('.') => self.at(&join(config.home(), name)),
                name => self.by_name(name),
            })
        });
        found.collect()
    }

    /// The types that one of the `typeRoots` has for a package.
    fn by_roots(&self, package: &str) -> Option<usize> {
        let mut roots = self
            .config
            .iter()
            .flat_map(|config| config.texts("typeRoots"));
        roots.find_map(|root| self.at(&join(root, package)))
    }

    /// The file that a package of the repository has for an import path.
    fn by_name(&self, spec: &str) -> Option<usize> {
        let own = self.graph.own;
        let file = own.file(spec).and_then(|source| self.at(&source.file));
        // Perhaps there is nothing but what a build has made.
        file.or_else(|| own.leads(spec).iter().find_map(|path| self.at(path)))
    }

    /// The file to which an import of another one leads.
    fn lead(&mut self, from: usize, written: &'f Written) -> Option<usize> {
        let own = self.graph.own;
        let from = &self.graph.files[from];
        match written {
            Written::Relative(path) => self.found(path),
            Written::Other(spec) => {
                let known = self.by_config.get(spec.as_str()).copied();
                let found = known.unwrap_or_else(|| {
                    let leads = self.config.iter().flat_map(|config| config.leads(spec));
                    let found = leads.into_iter().find_map(|path| self.at(&path));
                    self.by_config.insert(spec, found);
                    found
                });
                if found.is_some() {
                    found
                } else if spec.starts_with('#') {
                    let leads = own.inner(spec, from);
                    leads.iter().find_map(|path| self.at(path))
                } else {
                    let is_own = !own.is_elsewhere(spec, from);
                    let by_name = is_own.then(|| self.by_name(spec)).flatten();
                    by_name.or_else(|| self.by_roots(spec))
                }
            }
            Written::Types(name) => {
                let by_name = || (!own.is_elsewhere(name, from)).then(|| self.by_name(name));
                self.by_roots(name).or_else(|| by_name().flatten())
            }
        }
    }

    /// The file at an absolute path, which can lack its ending.
    fn at(&self, path: &str) -> Option<usize> {
        let path = self.graph.disk.inside(path)?;
        self.found(&key(path.as_str()))
    }

    /// The same for a path from the root, as the keys have it.
    fn found(&self, path: &str) -> Option<usize> {
        if self.suffixes.is_empty() {
            return self.named(path);
        }
        let mut suffixes = self.suffixes.iter();
        suffixes.find_map(|suffix| self.named(&format!("{path}{suffix}")))
    }

    fn named(&self, path: &str) -> Option<usize> {
        let files = &self.graph.files;
        let named = self.graph.known.get(path)?.files.iter();
        let named = named.filter(|(form, _)| *form != Form::Part);
        // The compiler takes `cart.js` before it looks into the folder `cart`.
        let rank = |(form, number): &&(Form, usize)| {
            let file = files[*number].as_str();
            let ending = &file[bare(file).len()..];
            (*form, ENDINGS.iter().position(|other| *other == ending))
        };
        let (_, number) = *named.min_by_key(rank)?;
        self.is_loaded(files[number].as_str()).then_some(number)
    }

    /// Does the compiler load a file like this when it is imported? For JavaScript and JSX that needs an option.
    fn is_loaded(&self, file: &str) -> bool {
        let Some(config) = self.config.as_ref().filter(|_| self.is_part) else {
            return true;
        };
        let has_tags = file.ends_with(".tsx") || file.ends_with(".jsx");
        (config.has_scripts() || !is_script(file))
            && (config.options().contains_key("jsx") || !has_tags)
    }
}

#[cfg(test)]
mod tests;
