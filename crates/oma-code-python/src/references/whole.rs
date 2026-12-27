//! Where a file is meant as a whole: by each import that names it, and by each name that stands for it then.
//!
//! An import gives the module a name, another file can take that name from there, and a package has its modules as
//! attributes. The text tells for nearly all of these places which file it is. What is left is a question about
//! definitions, because a place that leads to the file is a use of it.

use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use oma_code_core::{
    Answer, Context, Found, Language, Open, Place, ProjectPath, Refusal, Use, UseKind, Why, Word,
};

use super::alone::{self, Judge, Verdict};
use super::{entries, kind};
use crate::definition;
use crate::environment::{Environments, ROUNDS};
use crate::files::Files;
use crate::mentions::{Asked, Mention, Mentions};
use crate::origins::{Origins, Read};
use crate::tokens::{self, Kind, Role};
use crate::ty::{Spot, Target};

/// What the text of the files tells.
#[derive(Default)]
struct Told {
    uses: BTreeSet<Spot>,
    /// These texts name a file, and nobody knows who reads them.
    texts: BTreeSet<Spot>,
    /// Only `ty` can say what is meant here.
    left: Vec<Mention>,
}

pub fn uses(context: &Context, asked: &[ProjectPath]) -> Answer<Vec<Use>> {
    let files = Files::having(context, asked);
    let mut asked = Asked::files(&files, asked);
    let environments = Environments::new(&files);
    let mentions = Mentions::find(&files, &mut asked, &environments)?;
    let (uses, texts) = alone::in_paths(&files, &asked, &mentions, &environments)?;
    let texts = texts.into_iter().map(|left| left.mention.spot);
    let mut told = Told {
        uses,
        texts: texts.chain(mentions.named.iter().cloned()).collect(),
        left: vec![],
    };
    let (mut entries, mut open) = entries::uses(&files, &asked, &mentions, &environments)?;
    open.extend_from_slice(&mentions.open);
    let (step, _) = ROUNDS[0];
    for alike in environments.alike(&files, &mentions.files, &ProjectPath::root(), step)? {
        let origins = Origins::new(&files, Rc::clone(&alike.around));
        let judge = Judge::new(&asked, &mentions.modules, &origins);
        for path in alike.numbers.iter().map(|number| &mentions.files[*number]) {
            if let Some(read) = origins.read(path) {
                let begin = mentions.all.partition_point(|one| one.spot.path < *path);
                let here = mentions.all[begin..].iter();
                let here: Vec<_> = here.take_while(|one| one.spot.path == *path).collect();
                told.look(&judge, &read, &here, &loads(&asked, &origins, &read));
            }
        }
    }
    if !told.left.is_empty() {
        open.extend(told.ask(&files, &asked)?);
        open.extend(context.changed(&mentions.files));
    }
    for spot in told.texts.difference(&told.uses) {
        let Place { path, at } = place(&files, spot)?;
        let message = "the name is given as text".to_owned();
        open.push(Open::at(path, at, Why::Text, message));
    }
    // What starts a program is known better than the same text by itself.
    let starts = |open: &Open| {
        let mut starts = entries.iter().map(|entry| &entry.place);
        starts.any(|place| place.path == open.path && Some(place.at) == open.at)
    };
    open.retain(|open| !starts(open));
    open.sort_by(|a, b| (&a.path, a.at).cmp(&(&b.path, b.at)));
    open.dedup();
    let uses = told.uses.iter().map(|spot| {
        let tokens = files.tokens(&spot.path)?;
        let kind = match tokens.at(spot.offset) {
            Some(token) => kind::kind(&tokens, token, &asked),
            None => UseKind::Text,
        };
        let place = place(&files, spot)?;
        Ok(Use { place, kind })
    });
    let mut uses = uses.collect::<Result<Vec<_>, Refusal>>()?;
    uses.append(&mut entries);
    Ok(Found::new(uses, open))
}

fn place(files: &Files, spot: &Spot) -> Result<Place, Refusal> {
    let at = files.tokens(&spot.path)?.source().position(spot.offset);
    let path = spot.path.clone();
    Ok(Place { path, at })
}

impl Told {
    /// Sorts the places of one file, and the calls that load a module there.
    fn look(&mut self, judge: &Judge, read: &Read, here: &[&Mention], loads: &[Load]) {
        for mention in here {
            let spot = mention.spot.clone();
            match verdict(judge, read, mention, loads) {
                Verdict::Use => {
                    self.uses.insert(spot);
                }
                Verdict::Text => {
                    self.texts.insert(spot);
                }
                Verdict::Other => {}
                Verdict::Unknown | Verdict::Unclear => self.left.push((*mention).clone()),
            }
        }
        // In `f"{SHOP}.cart"` and in `import_module(CART)` there is no place with the name.
        for load in loads {
            let Range { start, end } = load.argument;
            let inside = Spot::new(&read.path, start)..Spot::new(&read.path, end);
            let is_told = |told: &BTreeSet<Spot>| told.range(inside.clone()).next().is_some();
            let told = match load.leads {
                Some(true) => &mut self.uses,
                None if !is_told(&self.uses) => &mut self.texts,
                _ => continue,
            };
            if !is_told(told) {
                told.extend(load.at.map(|at| Spot::new(&read.path, at)));
            }
        }
    }

    /// Asks where the names lead that are left, and gives back what is open there.
    fn ask(&mut self, files: &Files, asked: &Asked) -> Result<Vec<Open>, Refusal> {
        let mut open = Vec::new();
        let places = self.left.iter().map(|mention| asked_at(files, mention));
        let states = definition::states(files, &places.collect::<Result<Vec<_>, _>>()?)?;
        for (mention, state) in self.left.iter().zip(states) {
            let is_ours =
                |target: &Target| matches!(target, Target::Module(path) if asked.is_whole(path));
            let spot = mention.spot.clone();
            let is_text = files.tokens(&spot.path)?.kind(mention.token) == Some(Kind::Text);
            match state.open {
                _ if !state.is_unsure && state.targets.iter().any(is_ours) => {
                    self.uses.insert(spot);
                }
                Some(_) if is_text => {
                    self.texts.insert(spot);
                }
                Some((why, message)) => {
                    let Place { path, at } = place(files, &spot)?;
                    open.push(Open::at(path, at, why, message));
                }
                None => {}
            }
        }
        Ok(open)
    }
}

/// Where to ask what a name means. For `kart` in `from shop import cart as kart` that is `cart`, because `ty` can take
/// another import with this name for it.
fn asked_at(files: &Files, mention: &Mention) -> Result<Place, Refusal> {
    let path = &mention.spot.path;
    let tokens = files.tokens(path)?;
    let is_import = tokens.role_of(mention.token) == Role::Import;
    let target = tokens.import_alias_target(mention.token);
    let target = target.filter(|_| is_import);
    let spot = target.map(|target| Spot::new(path, tokens.range(target).start));
    place(files, spot.as_ref().unwrap_or(&mention.spot))
}

/// A call that loads a module, like `import_module(f"{SHOP}.cart")`.
struct Load<'r> {
    call: &'r tokens::Load,
    /// The argument with the name of the module.
    argument: Range<usize>,
    /// Does it load one of the files, or name one on the way? Nothing when nobody can tell.
    leads: Option<bool>,
    /// Where such a file is named in the argument, or where that begins. Nothing when no file is.
    at: Option<usize>,
}

fn loads<'r>(asked: &Asked, origins: &Origins, read: &'r Read) -> Vec<Load<'r>> {
    let tokens = &read.tokens;
    let source = tokens.source().as_str();
    let own = asked.names();
    let loads = tokens.loaded().iter().filter_map(|call| {
        let argument = call.range(tokens)?;
        let text = &source[argument.clone()];
        let begin = argument.start + text.find(|c: char| !c.is_whitespace())?;
        // The last place of a name in the argument.
        let last = |name: &str, is_so: &dyn Fn(usize) -> bool| {
            let word = Word::new(name, Language::Python);
            let places = word.places(text).map(|at| argument.start + at);
            places.filter(|at| is_so(*at)).last()
        };
        let modules = origins.loaded(read, call);
        let ours = modules
            .iter()
            .flatten()
            .flatten()
            .find(|module| asked.is_file(module));
        let (leads, at) = if let Some(module) = ours {
            let name = module.rsplit('/').next().unwrap_or(module);
            (Some(true), last(name, &|_| true).or(Some(begin)))
        } else if !modules.is_empty() && modules.iter().all(Option::is_some) {
            (Some(false), None)
        } else {
            // Such a text has no token of its own.
            let mut named = own
                .iter()
                .filter_map(|name| last(name, &|at| tokens.at(at).is_none()));
            let mut names = call.modules.iter().flat_map(|module| module.split('.'));
            let is_named = names.any(|name| own.contains(name));
            (None, named.next().or(is_named.then_some(begin)))
        };
        Some(Load {
            call,
            argument,
            leads,
            at,
        })
    });
    loads.collect()
}

/// What a place is. Where a call loads a module by a text, it is what the call loads.
fn verdict(judge: &Judge, read: &Read, mention: &Mention, loads: &[Load]) -> Verdict {
    let tokens = &read.tokens;
    let content = &tokens.source().as_str()[tokens.content(mention.token)];
    let is_of = |load: &&Load| {
        load.call.texts.contains(&mention.token) || load.argument.contains(&mention.spot.offset)
    };
    let of: Vec<_> = loads.iter().filter(is_of).collect();
    // `".cart"` in `SHOP + ".cart"` means nothing by itself.
    let is_piece = |load: &&Load| {
        let mut names = load.call.modules.iter();
        load.call.texts.contains(&mention.token) && !names.any(|name| name == content)
    };
    let known = match of.iter().any(is_piece) {
        true => Verdict::Text,
        false => judge.of_file(read, mention),
    };
    let leads = |to: Option<bool>| of.iter().any(|load| load.leads == to);
    match known {
        Verdict::Text if leads(Some(true)) => Verdict::Use,
        Verdict::Text if !of.is_empty() && !leads(None) => Verdict::Other,
        known => known,
    }
}
