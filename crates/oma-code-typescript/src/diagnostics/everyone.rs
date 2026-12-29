//! Who says in a project what holds for everyone, see `reach.rs`.
//!
//! To find that out somebody has to go from file to file as the compiler does, and in a large project somebody goes that way
//! anyway, see [`Trail`]. So both use the same. Only when nobody knows which way the compiler goes with a config, [`Reach`] looks
//! for them.

use std::collections::BTreeSet;
use std::path::Path;

use oma_code_core::{Language, ProjectPath, Word};
use rustc_hash::FxHashSet as HashSet;

use super::Check;
use crate::config::Options;
use crate::engine::{Each, Failure};
use crate::graph::Part;
use crate::program::{Checker, Compiler, Finding, Project};
use crate::reach::Reach;
use crate::trail::{self, Far, Trail};

#[derive(Default)]
pub(super) struct Everyone<'q> {
    /// The files of the project that can say something, or lead to somebody who does.
    from: Vec<ProjectPath>,
    /// Are these all of its files, and not only those with declarations?
    pub is_all: bool,
    /// Their numbers in the trail, when somebody has gone from there.
    numbers: Option<Vec<u32>>,
    far: Far,
    /// Who has been found without looking deep into packages.
    speaking: HashSet<String>,
    pub trail: Trail,
    /// The trail leads where these say.
    options: Options,
    /// In place of the trail.
    reach: Option<Reach<'q>>,
}

impl<'q> Everyone<'q> {
    /// Does nobody know the way of the compiler?
    pub fn is_special(&self) -> bool {
        self.reach.is_some()
    }

    /// From now on they are looked for behind these files.
    pub fn begin(&mut self, from: Vec<ProjectPath>, is_all: bool) {
        (self.from, self.is_all) = (from, is_all);
        (self.numbers, self.far, self.reach) = (None, Far::Step, None);
    }

    /// Whatever somebody has seen on the way can be different now.
    pub fn start_again(&mut self) {
        (self.trail, self.numbers, self.reach) = (Trail::default(), None, None);
    }

    /// Goes from file to file, unless somebody has been everywhere. `false`: nobody knows the way.
    fn go(
        &mut self,
        check: &Check<'q>,
        compiler: &mut Compiler,
        project: &Project,
    ) -> Result<bool, Failure> {
        // A script that no project has comes with an option of its own.
        if self.options != project.options {
            self.start_again();
            self.options = project.options.clone();
        }
        let (roots, asked) = (check.roots(project), check.asked(project));
        check.walk(compiler, project, &asked, |tools| {
            let trail = &mut self.trail;
            let from = self.numbers.get_or_insert_with(|| {
                let from = self.from.iter().map(|file| check.disk.full(file));
                trail.numbers(tools.sources, &from.collect::<Vec<_>>())
            });
            let from = [&trail.numbers(tools.sources, &roots)[..], from].concat();
            trail.reach(tools, &from, self.far)
        })
    }

    fn found(&self, asked: &HashSet<String>) -> trail::Everyone {
        let from = self.numbers.as_deref().unwrap_or_default();
        self.trail.everyone(from, asked, self.far)
    }

    /// The files that a project needs because of them: they, and the modules to which they or the `asked` files add something.
    pub fn files(
        &mut self,
        check: &Check<'q>,
        compiler: &mut Compiler,
        project: &Project,
        asked: &[(String, Part)],
    ) -> Result<Vec<String>, Failure> {
        if self.reach.is_none() && !self.go(check, compiler, project)? {
            let config = project.config.as_deref();
            let about = config.map(|config| check.configs.read(config));
            let from = self.from.clone();
            let reach = Reach::new(check.context, check.disk, check.ways, about, from)?;
            self.reach = Some(reach);
        }
        if let Some(reach) = &mut self.reach {
            for (file, part) in asked {
                reach.remember(file, part);
            }
            let mut files = reach.added_to()?;
            files.extend_from_slice(reach.speaking());
            return Ok(files);
        }
        let asked = check.asked(project);
        let mut found = self.found(&asked);
        if found.is_any_missing && self.far == Far::Step {
            // Perhaps a package deep below another one imports it.
            self.far = Far::End;
            self.go(check, compiler, project)?;
            found = self.found(&asked);
        }
        self.speaking = found.speaking.iter().cloned().collect();
        found.speaking.append(&mut found.added_to);
        Ok(found.speaking)
    }

    /// Those that are not loaded and declare something with a name that is missing.
    pub fn explaining(
        &mut self,
        check: &Check<'q>,
        compiler: &mut Compiler,
        project: &Project,
        said: &Each<Vec<Finding>>,
    ) -> Result<Vec<String>, Failure> {
        let said = said.iter().flatten().flatten();
        let missing: BTreeSet<_> = said.flat_map(|one| one.message.missing()).collect();
        if missing.is_empty() {
            return Ok(Vec::new());
        }
        let mut files = self.deeper(check, compiler, project)?;
        let words = missing
            .iter()
            .map(|name| Word::new(name, Language::TypeScript));
        let words: Vec<_> = words.collect();
        let checker = Checker::new(compiler, &compiler.programs()[0]);
        files.retain(|file| {
            let text = check.context.read_outside(Path::new(file));
            let has_one = |text: &str| words.iter().any(|word| word.is_in(text));
            text.is_ok_and(|text| has_one(text.as_str())) && !checker.knows(file)
        });
        Ok(files)
    }

    /// Those that lie deep in packages, where nobody has looked before.
    fn deeper(
        &mut self,
        check: &Check<'q>,
        compiler: &mut Compiler,
        project: &Project,
    ) -> Result<Vec<String>, Failure> {
        if let Some(reach) = &mut self.reach {
            let known = reach.speaking().len();
            reach.finish()?;
            return Ok(reach.speaking()[known..].to_vec());
        }
        if self.far == Far::End {
            return Ok(Vec::new());
        }
        self.far = Far::End;
        self.go(check, compiler, project)?;
        let mut all = self.found(&HashSet::default()).speaking;
        all.retain(|file| !self.speaking.contains(file));
        Ok(all)
    }
}
