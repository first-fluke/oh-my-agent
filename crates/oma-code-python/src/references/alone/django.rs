//! Django copies upper-case names from the module named by DJANGO_SETTINGS_MODULE.
//! Find those uses before asking for types. A type for the settings proxy cannot say
//! which module supplied an attribute.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use oma_code_core::{ProjectPath, Refusal, Why};

use super::super::Left;
use super::{Judge, Verdict};
use crate::environment::{Environments, ROUNDS};
use crate::files::{Files, PYTEST};
use crate::fixtures::{asking, fixture_name, is_given};
use crate::mentions::{Asked, Look, Mention, Mentions};
use crate::origins::{Origin, Origins, Read};
use crate::tokens::{Kind, Role, Tokens, in_name};
use crate::ty::Spot;

const KEY: &str = "DJANGO_SETTINGS_MODULE";

/// Each application can have its own settings. Keep the file with the name so
/// that the module is looked up from where the application starts.
#[derive(Default)]
struct Settings {
    modules: BTreeSet<(ProjectPath, String)>,
    fixtures: BTreeSet<ProjectPath>,
}

impl Settings {
    fn find(files: &Files) -> Result<Self, Refusal> {
        let mut settings = Self::default();
        for path in files.all()? {
            let mut add = |module: &str| {
                if module
                    .split('.')
                    .all(|part| !part.is_empty() && part.chars().all(in_name))
                {
                    settings.modules.insert((path.clone(), module.to_owned()));
                }
            };
            match path.name() {
                "manage.py" | "wsgi.py" | "asgi.py" | "celery.py" | "conftest.py" => {
                    let tokens = files.tokens(&path)?;
                    if path.name() == "conftest.py" && has_fixture(&tokens) {
                        settings.fixtures.insert(path.folder());
                    }
                    for key in 0..tokens.len() {
                        if string(&tokens, key) != Some(KEY) {
                            continue;
                        }
                        let value = match tokens.text(key + 1) {
                            "," if key >= 4
                                && tokens.before(key) == "("
                                && tokens.is(key - 2, "setdefault")
                                && tokens.is(key - 3, ".")
                                && tokens.is(key - 4, "environ") =>
                            {
                                key + 2
                            }
                            "]" if key >= 2
                                && tokens.before(key) == "["
                                && tokens.is(key - 2, "environ")
                                && tokens.is(key + 2, "=") =>
                            {
                                key + 3
                            }
                            _ => continue,
                        };
                        if let Some(module) = string(&tokens, value)
                            && (value + 1 == tokens.around(key).end
                                || tokens.is(value + 1, ")")
                                || tokens.is(value + 1, ",") && tokens.is(value + 2, ")"))
                        {
                            add(module);
                        }
                    }
                }
                name if PYTEST.contains(&name) => {
                    let source = files.context.read(&path)?;
                    let mut pytest = false;
                    for line in source.as_str().lines().map(str::trim) {
                        if line.starts_with('[') {
                            pytest = matches!(
                                line,
                                "[pytest]"
                                    | "[tool:pytest]"
                                    | "[tool.pytest]"
                                    | "[tool.pytest.ini_options]"
                            );
                            continue;
                        }
                        if !pytest {
                            continue;
                        }
                        let Some((key, value)) = line.split_once('=') else {
                            continue;
                        };
                        let value = value.split('#').next().unwrap_or_default().trim();
                        match key.trim() {
                            KEY | "django_settings_module" => add(value.trim_matches(['\'', '"'])),
                            "addopts" => {
                                let mut options = value
                                    .split_whitespace()
                                    .map(|part| part.trim_matches(['\'', '"', ',', '[', ']']));
                                while let Some(option) = options.next() {
                                    if let Some(module) = option.strip_prefix("--ds=") {
                                        add(module);
                                    } else if option == "--ds"
                                        && let Some(module) = options.next()
                                    {
                                        add(module);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(settings)
    }

    fn nearest(&self, path: &ProjectPath) -> Option<ProjectPath> {
        self.modules
            .iter()
            .map(|(file, _)| file.folder())
            .filter(|folder| path.is_within(folder))
            .max_by_key(|folder| folder.as_str().len())
    }

    fn verdict(&self, judge: &Judge, nearest: Option<&ProjectPath>) -> Verdict {
        let mut verdict = None;
        for (file, module) in &self.modules {
            if nearest.is_some_and(|folder| file.folder() != *folder) {
                continue;
            }
            let parts: Vec<_> = module.split('.').collect();
            let Some(ways) = judge.origins.in_path(file, &parts) else {
                return Verdict::Unclear;
            };
            for (origin, count) in ways {
                let Origin::Module(there) = &origin else {
                    return Verdict::Unclear;
                };
                if count != parts.len() {
                    return Verdict::Unclear;
                }
                let name = &judge.asked.name;
                let found = match judge.origins.member(&origin, name) {
                    Some(Origin::Unclear) => judge.origins.after_assignment(there, name),
                    other => other,
                };
                let Some(found @ Origin::Made(..)) = found else {
                    return Verdict::Unclear;
                };
                let one = judge.of(&found);
                if verdict.replace(one).is_some_and(|before| before != one) {
                    return Verdict::Unclear;
                }
            }
        }
        verdict.unwrap_or(Verdict::Unclear)
    }
}

fn string(tokens: &Tokens, at: usize) -> Option<&str> {
    (tokens.kind(at) == Some(Kind::Text) && !tokens.is_bytes(at))
        .then(|| &tokens.source().as_str()[tokens.content(at)])
}

fn has_fixture(tokens: &Tokens) -> bool {
    (0..tokens.len()).any(|at| {
        tokens.before(at) == "def"
            && fixture_name(tokens, at).is_some_and(|name| {
                tokens.is(name, "settings") || string(tokens, name) == Some("settings")
            })
    })
}

fn fixture(read: &Read, object: usize) -> Option<bool> {
    let tokens = &read.tokens;
    if !tokens.is(object, "settings") || tokens.before(object) == "." {
        return None;
    }
    let owners = read.owners("settings")?;
    let mut places = owners.made_by(owners.at(object)?.by);
    let at = places.next()?;
    let test = asking(tokens, at)?;
    Some(
        tokens.role_of(at) == Role::Parameter
            && places.next().is_none()
            && !is_given(tokens, test, "settings")
            && !has_fixture(tokens),
    )
}

impl Judge<'_, '_, '_> {
    fn setting(&self, read: &Read, token: usize, settings: &Settings) -> Option<Look> {
        let tokens = &read.tokens;
        let name = &self.asked.name;
        let object = match tokens.kind(token)? {
            Kind::Name if tokens.is(token, name) => match tokens.role_of(token) {
                Role::Attribute => token.checked_sub(2)?,
                Role::Argument => {
                    let called = tokens.called(token)?;
                    if tokens.is(called, "settings")
                        && called >= 2
                        && tokens.before(called) == "."
                        && tokens.is(called - 2, "self")
                    {
                        let class = tokens.class_around(called)?;
                        let is_case = |base| {
                            tokens.kind(base) == Some(Kind::Name)
                                && matches!(self.origins.at(read, base),
                            Origin::Foreign(path) if matches!(path.as_str(), "django.test.TestCase" | "django.test.SimpleTestCase" | "django.test.TransactionTestCase"))
                        };
                        return tokens.around(class).any(is_case).then_some(Look::Name);
                    }
                    let Origin::Foreign(whole) = self.origins.at(read, called) else {
                        return None;
                    };
                    return matches!(
                        whole.as_str(),
                        "django.test.override_settings"
                            | "django.test.modify_settings"
                            | "django.test.utils.override_settings"
                            | "django.test.utils.modify_settings"
                    )
                    .then_some(Look::Name);
                }
                _ => return None,
            },
            Kind::Text => {
                let text = string(tokens, token)?;
                if text.strip_prefix("django.conf.settings.") == Some(name)
                    && self.is_followed(read, token)
                {
                    return Some(Look::Text);
                }
                if text != name {
                    return None;
                }
                if self.attribute_argument(read, token) != Some(true) {
                    let called = tokens.called(token)?;
                    let patch = self.origins.at(read, called);
                    if !matches!(patch, Origin::Foreign(ref path)
                        if matches!(path.as_str(), "unittest.mock.patch.object" | "mock.patch.object"))
                        || tokens.before(token) != ","
                        || tokens
                            .beside(token)
                            .filter(|at| tokens.is(*at, ","))
                            .count()
                            != 1
                    {
                        return None;
                    }
                }
                tokens.subject(token)?
            }
            _ => return None,
        };
        if tokens.kind(object) != Some(Kind::Name) {
            return None;
        }
        let imported = matches!(self.origins.at(read, object), Origin::Foreign(ref path) if path == "django.conf.settings");
        let from_test = || {
            !settings.modules.is_empty()
                && fixture(read, object) == Some(true)
                && !settings
                    .fixtures
                    .iter()
                    .any(|folder| read.path.is_within(folder))
        };
        (imported || from_test()).then_some(if tokens.kind(token) == Some(Kind::Text) {
            Look::Member
        } else {
            Look::Name
        })
    }
}

pub fn uses(
    files: &Files,
    asked: &Asked,
    mentions: &mut Mentions,
    environments: &Environments,
    (uses, open): &mut (BTreeSet<Spot>, Vec<Left>),
) -> Result<(), Refusal> {
    let paths = &mentions.settings;
    if paths.is_empty() {
        return Ok(());
    }
    let settings = Settings::find(files)?;
    let mut known = BTreeSet::new();
    for alike in environments.alike(files, paths, &ProjectPath::root(), ROUNDS[0].0)? {
        let origins = Origins::new(files, Rc::clone(&alike.around));
        let judge = Judge::new(asked, &mentions.modules, &origins);
        let mut by_folder = BTreeMap::new();
        for number in alike.numbers {
            let Some(read) = origins.read(&paths[number]) else {
                continue;
            };
            let tokens = &read.tokens;
            let mut verdict = None;
            for token in 0..tokens.len() {
                let Some(look) = judge.setting(&read, token, &settings) else {
                    continue;
                };
                let offset = match look {
                    Look::Name => tokens.range(token).start,
                    _ => tokens.content(token).end - asked.name.len(),
                };
                let spot = Spot::new(&read.path, offset);
                known.insert(spot.clone());
                match verdict.get_or_insert_with(|| {
                    let folder = settings.nearest(&read.path);
                    *by_folder
                        .entry(folder)
                        .or_insert_with_key(|folder| settings.verdict(&judge, folder.as_ref()))
                }) {
                    Verdict::Use => {
                        uses.insert(spot);
                    }
                    Verdict::Other => {}
                    _ => {
                        let mention = Mention { spot, token, look };
                        let message = "which module supplies this Django setting depends on DJANGO_SETTINGS_MODULE";
                        open.push(Left::new(mention, Why::Undecided, message.to_owned()));
                    }
                }
            }
        }
    }
    mentions
        .all
        .retain(|mention| !known.contains(&mention.spot));
    Ok(())
}
