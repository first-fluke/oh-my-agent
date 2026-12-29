//! What is wrong in files of a large project, without all that it imports.
//!
//! The compiler would read thousands of files before it looks at the first type, and then it needs a few of them. So somebody
//! goes through all of them before it, see [`Trail`], and its checker gets those that it asks for. One that comes that late
//! has no place among the others. So the compiler begins once more with all that came, until no other one comes. Then it
//! says the same as with the whole project.

use std::sync::Arc;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashSet as HashSet;

use super::{Check, OUT_OF_PLACE, misplaced};
use crate::engine::{Each, Failure};
use crate::late::Demand;
use crate::program::{Checker, Compiler, Finding, Level, Project};
use crate::trail::Trail;

/// When others still come after so many looks at a project, all of it is loaded.
const MOST_LOOKS: usize = 6;

/// The checker will ask for most of the declarations that lie nearest behind the imports of a file, one after the other. So those
/// among this much text come from the beginning on, and several threads read them at once.
const NEAR: usize = 6 << 20;

/// What the compiler has found in each of the files.
type Said = Each<Vec<Finding>>;

/// How the compiler gets the files of a project.
pub(super) enum Way {
    /// All of them at once. For the number see [`Project::ahead`].
    AtOnce(Option<usize>),
    /// Most of them when its checker asks for them.
    OnDemand(Box<Trail>),
}

impl Way {
    /// Could somebody go through the files of the project as the compiler does, see [`Trail`]? `has_answer`: this way has given
    /// one for the same files. Then it mostly does so again.
    pub(super) fn can_change(&self, has_answer: bool) -> bool {
        match self {
            Self::AtOnce(ahead) => !has_answer && ahead.is_some_and(|ahead| ahead < usize::MAX),
            Self::OnDemand(_) => true,
        }
    }

    /// Asks in this way, and when that gives no answer, in the other one from then on. A project can be too large for the first
    /// way, and not every project can go the second one. In the end all of it is loaded, whatever comes of that.
    fn go(
        &mut self,
        mut ask: impl FnMut(&mut Self) -> Result<Option<Said>, Failure>,
    ) -> Result<Said, Failure> {
        loop {
            if let Some(said) = ask(self)? {
                return Ok(said);
            }
            *self = match self {
                Self::AtOnce(_) => Self::OnDemand(Box::default()),
                Self::OnDemand(_) => Self::AtOnce(None),
            };
        }
    }
}

impl Check<'_> {
    /// What the compiler says about these files of a project.
    pub(super) fn ask(
        &self,
        compiler: &mut Compiler,
        project: &Project,
        files: &[&ProjectPath],
        is_declared: bool,
        way: &mut Way,
    ) -> Result<Said, Failure> {
        way.go(|way| match way {
            Way::AtOnce(ahead) => self.ask_at_once(compiler, project, files, is_declared, *ahead),
            Way::OnDemand(trail) => {
                self.ask_on_demand(compiler, project, files, is_declared, trail)
            }
        })
    }

    /// Nothing when the project is too large for it. Nor when the compiler fails at one of the files: perhaps it does not in the
    /// other way. Without `ahead` there is no other one.
    fn ask_at_once(
        &self,
        compiler: &mut Compiler,
        project: &Project,
        files: &[&ProjectPath],
        is_declared: bool,
        ahead: Option<usize>,
    ) -> Result<Option<Said>, Failure> {
        let project = Project {
            ahead,
            ..project.clone()
        };
        if !compiler.load(Level::Errors, vec![project])? {
            return Ok(None);
        }
        let checker = Checker::new(compiler, &compiler.programs()[0]);
        let said = checker.decide(files, |file| checker.findings(file, is_declared))?;
        let is_all = ahead.is_none() || said.iter().all(Result::is_ok);
        Ok(is_all.then_some(said))
    }

    /// Nothing when only the whole project can say it.
    fn ask_on_demand(
        &self,
        compiler: &mut Compiler,
        project: &Project,
        files: &[&ProjectPath],
        is_declared: bool,
        trail: &mut Trail,
    ) -> Result<Option<Said>, Failure> {
        let asked: HashSet<_> = files.iter().map(|file| self.disk.full(file)).collect();
        if !compiler.follow(project, &asked, trail, &mut self.ways.all_parts())? {
            return Ok(None);
        }
        let walk = trail.walk();
        let rest = Arc::new(walk.rest());
        let mut more = walk.near(&asked, NEAR);
        // Each look at a project is about the same files, and mostly needs the same.
        more.extend(trail.needed.iter().cloned());
        let mut first = walk.first(&asked, &more);
        for _ in 0..MOST_LOOKS {
            let demand = Demand {
                files: first.clone(),
                asked: asked.clone(),
                rest: Some(rest.clone()),
            };
            let project = Project {
                demand: Some(Arc::new(demand)),
                ..project.clone()
            };
            compiler.load(Level::Errors, vec![project])?;
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            if !checker.begins_as_wanted() {
                return Ok(None);
            }
            let said = checker.decide(files, |file| checker.findings(file, is_declared))?;
            if checker.is_lost() {
                return Ok(None);
            }
            // Any module that exports the same as another one could be the one that a message names.
            more.extend(checker.late());
            more.extend(walk.passing(&checker.named()));
            let next = walk.first(&asked, &more);
            if next == first {
                trail.needed = more;
                return Ok(said.iter().all(Result::is_ok).then_some(said));
            }
            first = next;
        }
        Ok(None)
    }

    /// What the compiler says about files that should not be in a project, where these import them, and maybe more. It says so only
    /// once for each, at the first import of it. `whole`: the project with all files that its config lists. `is_out`: can this
    /// one be such a file?
    pub(super) fn out_of_place(
        &self,
        compiler: &mut Compiler,
        whole: &Project,
        files: &[&ProjectPath],
        is_declared: bool,
        is_out: impl Fn(&str) -> bool,
        way: &mut Way,
    ) -> Result<Said, Failure> {
        way.go(|way| match way {
            Way::AtOnce(ahead) => self.ask_at_once(compiler, whole, files, is_declared, *ahead),
            Way::OnDemand(trail) => self.first_imports(compiler, whole, files, &is_out, trail),
        })
    }

    /// The same by the way of the compiler. Nothing when only the compiler knows which import comes first.
    fn first_imports(
        &self,
        compiler: &mut Compiler,
        whole: &Project,
        files: &[&ProjectPath],
        is_out: impl Fn(&str) -> bool,
        trail: &mut Trail,
    ) -> Result<Option<Said>, Failure> {
        let asked = files.iter().map(|file| self.disk.full(file)).collect();
        if !compiler.follow(whole, &asked, trail, &mut self.ways.all_parts())? {
            return Ok(None);
        }
        let walk = trail.walk();
        let mut all = Vec::new();
        for file in files {
            let full = self.disk.full(file);
            if !trail.leads(&full).any(&is_out) {
                all.push(Ok(Vec::new()));
                continue;
            }
            let demand = Demand {
                files: vec![full.clone()],
                asked: [full.clone()].into_iter().collect(),
                rest: None,
            };
            let alone = Project {
                demand: Some(Arc::new(demand)),
                files: [(*file).clone()].into_iter().collect(),
                config: whole.config.clone(),
                options: whole.options.clone(),
                ..Project::default()
            };
            compiler.load(Level::Errors, vec![alone])?;
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let said = checker.decide(&[file], |file| checker.misplaced(file))?;
            let is_first = |one: &Finding| {
                let importer = misplaced(&one.message.text)
                    .and_then(|other| walk.importer(&checker.key(other)));
                importer == Some(full.as_str())
            };
            all.extend(said.into_iter().map(|said| {
                let mut said = said?;
                said.retain(|one| OUT_OF_PLACE.contains(&one.code) && is_first(one));
                Ok(said)
            }));
        }
        Ok(Some(all))
    }
}
