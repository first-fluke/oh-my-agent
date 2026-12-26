//! Which files of the project the analyzer reads for others.

use std::sync::{Mutex, PoisonError};

use oma_code_core::{ProjectPath, Refusal};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::project::{Project, addresses};
use crate::world::{F, World};

/// Where the files of a question lead.
pub struct Reads<'w, 'a> {
    world: &'w World<'a>,
    /// The addresses in each file, by its number. Nothing for one that is not there.
    addresses: FxHashMap<u32, Option<Vec<String>>>,
}

impl<'w, 'a> Reads<'w, 'a> {
    pub fn new(world: &'w World<'a>) -> Self {
        Reads {
            world,
            addresses: FxHashMap::default(),
        }
    }

    /// These files, and all in the folder of the project to which they lead, also through others and under every
    /// condition. For each: is it there? Without those that the world has read; it knows them itself.
    ///
    /// # Errors
    /// The question is over.
    pub fn of(
        &mut self,
        project: &mut Project<'_, 'a>,
        files: &[F<'a>],
    ) -> Result<Vec<(ProjectPath, bool)>, Refusal> {
        let world = self.world;
        let mut seen: FxHashSet<u32> = files.iter().map(|file| file.id).collect();
        let mut found = Vec::new();
        let mut round = files.to_vec();
        while !round.is_empty() {
            self.read(&round)?;
            let mut next = Vec::new();
            for file in round {
                let addresses = &self.addresses[&file.id];
                let path = world.inside(file).filter(|_| !world.is_loaded(file));
                found.extend(path.map(|path| (path, addresses.is_some())));
                for uri in addresses.iter().flatten() {
                    // The analyzer knows only packages that are installed.
                    if project.packages.lacks(uri).is_some() {
                        continue;
                    }
                    let Some(target) = project.place(uri, file) else {
                        continue;
                    };
                    let matters =
                        world.is_inside(target.path) || project.packages.leads_back(world, target);
                    if matters && seen.insert(target.id) {
                        next.push(target);
                    }
                }
            }
            round = next;
        }
        Ok(found)
    }

    /// Reads several at once. Their texts do not stay: together they can take more memory than all the rest.
    fn read(&mut self, files: &[F<'a>]) -> Result<(), Refusal> {
        let world = self.world;
        let mut new = FxHashMap::default();
        for file in files {
            if self.addresses.contains_key(&file.id) {
                continue;
            }
            let path = world.inside(file).filter(|_| !world.is_loaded(file));
            let known = match path {
                Some(path) => {
                    new.insert(path, file.id);
                    None
                }
                None => world.source(file),
            };
            let known = known.map(|text| addresses(text.as_str()));
            self.addresses.insert(file.id, known);
        }
        let paths: Vec<ProjectPath> = new.keys().cloned().collect();
        let known = Mutex::new(&mut self.addresses);
        world.context.look_into(&paths, |path, text| {
            let all = addresses(text.as_str());
            let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
            known.insert(new[path], Some(all));
            None::<()>
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::Root;
    use oma_code_core::testing::Project as Folder;

    use super::*;
    use crate::packages::Packages;
    use crate::syntax::arena::Arena;

    #[test]
    fn what_the_analyzer_reads_for_a_file() {
        let asked = "import 'b.dart' if (dart.library.io) 'c.dart';\nimport 'dart:io';\n\
            import 'package:gone/x.dart';\nexport 'package:own/d.dart';\npart 'a.g.dart';\n";
        let folder = Folder::new(&[
            ("app/lib/a.dart", asked),
            ("app/lib/b.dart", "/// @docImport 'e.dart';\nlibrary;\n"),
            (
                "app/lib/c.dart",
                "import 'a.dart';\nimport 'package:other/o.dart';\nimport 'package:plain/p.dart';\n",
            ),
            ("app/lib/e.dart", ""),
            // Nobody needs it.
            ("app/lib/f.dart", "import 'a.dart';\n"),
            ("app/packages/own/lib/d.dart", "part 'd/part.dart';\n"),
            (
                "app/packages/own/lib/d/part.dart",
                "part of '../d.dart';\nimport '../g.dart';\n",
            ),
            ("app/packages/own/lib/g.dart", ""),
            ("app/packages/own/lib/h.dart", ""),
            ("app/packages/own/lib/i.dart", ""),
            // A package of others that needs one of the project, and one that does not.
            ("cache/other/lib/o.dart", "export 'package:own/h.dart';\n"),
            ("cache/plain/lib/p.dart", "export 'package:own/i.dart';\n"),
            (
                "app/.dart_tool/package_config.json",
                r#"{"configVersion": 2, "packages": [
                    {"name": "app", "rootUri": "../", "packageUri": "lib/"},
                    {"name": "own", "rootUri": "../packages/own", "packageUri": "lib/"},
                    {"name": "other", "rootUri": "../../cache/other", "packageUri": "lib/"},
                    {"name": "plain", "rootUri": "../../cache/plain", "packageUri": "lib/"}]}"#,
            ),
            (
                "app/.dart_tool/package_graph.json",
                r#"{"packages": [{"name": "other", "dependencies": ["own"]}, {"name": "plain"}]}"#,
            ),
        ]);
        let context = folder.context_in(Root::open(&folder.root().path().join("app")).unwrap());
        let arena = Arena::default();
        let world = World::new(&arena, &context, None, None);
        let config = world.file(&format!("{}/.dart_tool/package_config.json", world.root()));
        let mut project = Project::new(&world, Packages::read(&world, config));
        let asked = [world.own_file(&ProjectPath::new("lib/a.dart").unwrap())];
        let found = Reads::new(&world).of(&mut project, &asked).unwrap();
        let show = |(path, is_there): (ProjectPath, bool)| match is_there {
            true => path.to_string(),
            false => format!("{path} is not there"),
        };
        let mut found: Vec<String> = found.into_iter().map(show).collect();
        found.sort();
        let expected = [
            "lib/a.dart",
            "lib/a.g.dart is not there",
            "lib/b.dart",
            "lib/c.dart",
            "lib/e.dart",
            "packages/own/lib/d.dart",
            "packages/own/lib/d/part.dart",
            "packages/own/lib/g.dart",
            "packages/own/lib/h.dart",
        ];
        assert_eq!(found, expected);
    }
}
