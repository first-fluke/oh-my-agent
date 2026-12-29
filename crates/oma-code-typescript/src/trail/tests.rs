use std::collections::BTreeSet;
use std::rc::Rc;

use oma_code_core::ProjectPath;

use super::*;
use crate::config::Configs;
use crate::demand::tests::at_random;
use crate::disk::Disk;
use crate::late::Demand;
use crate::own::Own;
use crate::program::{Checker, Compiler, Level, Project};
use crate::random::Random;
use crate::testing::sources;
use crate::traps::write;

/// Goes the way through each project of a repository. `work` gets nothing for one that refers to others: only the compiler knows
/// what comes with it.
fn each(text: &str, mut work: impl FnMut(&mut Compiler, Project, Walk)) {
    let (repository, _) = write(text);
    let context = repository.context();
    let disk = Disk::new(&context);
    let own = Own::new(&disk);
    let mut compiler = Compiler::start(&context, &disk).unwrap();
    let configs = Configs::new(&disk, &own, compiler.is_exact());
    let files = sources(&context);
    for config in configs.projects() {
        let config: Rc<str> = config.into();
        let of_config = |file: &&ProjectPath| configs.has(Some(&config), file);
        let project = Project {
            files: files.iter().filter(of_config).cloned().collect(),
            config: Some(config.clone()),
            ..Project::default()
        };
        let asked = project.files.iter().map(|file| disk.full(file)).collect();
        let (mut trail, mut parts) = (Trail::default(), Parts::default());
        let is_known = compiler.follow(&project, &asked, &mut trail, &mut parts);
        if is_known.unwrap() {
            work(&mut compiler, project, trail.walk());
        }
    }
}

/// Where several files declare the same, the first one counts. So the order has to be that of the compiler.
#[test]
fn the_way_of_the_compiler() {
    let traps = include_str!("../../traps/errors.txt").split("##### ");
    let traps = traps.skip(1).map(str::to_owned);
    let random = (0..20).map(|number| at_random(&mut Random(number)));
    let mut count = 0;
    for text in traps.chain(random) {
        each(&text, |compiler, project, walk| {
            compiler.load(Level::Errors, vec![project]).unwrap();
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            let theirs: Vec<_> = checker.first().collect();
            assert_eq!(walk.files().collect::<Vec<_>>(), theirs, "{text}");
            count += usize::from(theirs.len() > 2);
        });
    }
    assert!(count > 40, "{count}");
}

/// The parts of a package can refer to each other in a circle, and any of them can come first. On demand the compiler gets
/// each file in its place all the same.
#[test]
fn a_package_in_a_circle_on_demand() {
    const PACKAGE: &str = r#"
=== low/index.d.ts
/// <reference path="./array.d.ts" />
/// <reference path="./date.d.ts" />
export interface Low {}
=== low/array.d.ts
import low = require("./index");
declare module "./index" { interface Low { first: 1 } }
=== low/date.d.ts
import low = require("./index");
declare module "./index" { interface Low { now: 1 } }
=== src/a.ts
import type { Low } from "../low/index";
export const a = (low: Low) => low.now;
"#;
    for first in [
        "low/index.d.ts",
        "low/array.d.ts",
        "low/date.d.ts",
        "src/a.ts",
    ] {
        let text =
            format!("=== tsconfig.json\n{{\"files\": [\"{first}\", \"src/a.ts\"]}}{PACKAGE}");
        each(&text, |compiler, project, walk| {
            let asked = walk.files().filter(|file| file.ends_with("/a.ts"));
            let asked: HashSet<_> = asked.map(str::to_owned).collect();
            let demand = Demand {
                files: walk.first(&asked, &HashSet::default()),
                asked,
                rest: Some(Arc::new(walk.rest())),
            };
            assert_eq!(demand.files.len(), 4);
            let project = Project {
                demand: Some(Arc::new(demand)),
                ..project
            };
            compiler.load(Level::Errors, vec![project]).unwrap();
            let checker = Checker::new(compiler, &compiler.programs()[0]);
            assert!(checker.begins_as_wanted(), "{first}");
        });
    }
}

/// Code only takes room. And a file that finds none does not lead to others either.
#[test]
fn what_lies_nearest() {
    let found = |name: &str| Found {
        name: name.to_owned(),
        path: Path::new(name),
        package: None,
        is_packed: false,
    };
    let seen = |by, length, leads: &str| Seen {
        leads: leads.split(' ').map(|name| (by, found(name))).collect(),
        length,
        ..Seen::default()
    };
    let mut numbers = Numbers::default();
    let files = [
        (
            "/asked.ts",
            seen(By::Import, 9, "/near.d.ts /code.ts /large.d.ts"),
        ),
        ("/near.d.ts", seen(By::Import, 3, "/asked.ts")),
        ("/code.ts", seen(By::Import, 2, "/far.d.ts /near.d.ts")),
        ("/large.d.ts", seen(By::Import, 7, "/behind.d.ts")),
        ("/far.d.ts", seen(By::Import, 1, "/code.ts")),
        ("/behind.d.ts", seen(By::Import, 1, "/far.d.ts")),
    ];
    for (name, _) in &files {
        numbers.of(&found(name));
    }
    let mut new = Vec::new();
    let mut file = |seen| numbers.file(seen, &mut new);
    let trail = Trail {
        files: files.map(|(_, seen)| file(seen)).into(),
        config: file(seen(By::Path, 0, "/asked.ts")),
        numbers,
        ..Trail::default()
    };
    let near = |most| {
        let asked = HashSet::from_iter(["/asked.ts".to_owned()]);
        let near = trail.walk().near(&asked, most);
        Vec::from_iter(BTreeSet::from_iter(near)).join(" ")
    };
    assert_eq!(near(2), "");
    assert_eq!(near(5), "/near.d.ts");
    assert_eq!(near(11), "/far.d.ts /near.d.ts");
    assert_eq!(near(14), "/behind.d.ts /far.d.ts /large.d.ts /near.d.ts");
}

/// What a module asks for, by its text and by its syntax tree. Nothing when the text leaves a doubt.
fn asked(name: &str, text: &str) -> Option<[Vec<String>; 2]> {
    let mut part = Part::exact(name, text);
    part.leads.truncate(part.exact.as_ref()?.sure?);
    let region = Region::new(64 << 10);
    let _scope = region.enter();
    let options = SourceFileParseOptions {
        file_name: name.to_owned(),
        path: Path::new(name),
        ..SourceFileParseOptions::default()
    };
    let kind = ensure_script_kind_from_file_name(name);
    let file = parse_source_file_owned(options, text.to_owned(), kind);
    assert!(!speaks_for_everyone(file), "speaks for everyone: {text}");
    let refers = [
        file.referenced_files().len(),
        file.type_reference_directives().len(),
        file.lib_reference_directives().len(),
    ];
    assert_eq!(refers, [0; 3], "{text}");
    let theirs = file.imports().iter().map(|path| {
        let is_statement = path.parent().is_some_and(|import| {
            tsrs_ast::is_import_declaration(import) || tsrs_ast::is_export_declaration(import)
        });
        assert!(is_statement, "a call: {text}");
        path.text().to_owned()
    });
    Some([part.leads, theirs.collect()])
}

/// The same text after a few careless edits.
fn edited(random: &mut Random, text: &str) -> String {
    const NEW: [&str; 32] = [
        "{", "}", "(", ")", "[", "]", "<", ">", "\"", "'", "`", "/*", "*/", "//", "/", "*", ",",
        ";", ":", "=", "=>", ".", "import ", "export ", "from ", "type ", "as ", "const ",
        "return ", "typeof ", "do ", "\n",
    ];
    let mut text = text.to_owned();
    for _ in 0..=random.below(3) {
        // Most imports stand at the beginning.
        let most = if random.below(3) == 0 {
            text.len()
        } else {
            text.len().min(1500)
        };
        let at = text.floor_char_boundary(random.below(most + 1));
        let is_part = |sign: char| sign.is_alphanumeric();
        let from = text[..at]
            .rfind(|sign| !is_part(sign))
            .map_or(0, |at| text.ceil_char_boundary(at + 1));
        let to = text[at..]
            .find(|sign| !is_part(sign))
            .map_or(text.len(), |end| at + end);
        let next = text[at..]
            .chars()
            .next()
            .map_or(at, |sign| at + sign.len_utf8());
        match random.below(6) {
            0 => text.replace_range(from..to, ""),
            1 => text.replace_range(at..next, ""),
            2 => text.insert_str(at, NEW[random.below(NEW.len())]),
            3 => text.insert_str(to, NEW[random.below(NEW.len())]),
            4 => {
                // Everything up to the end of a line, or up to the next one with an end.
                let end = text[at..]
                    .find('\n')
                    .map_or(text.len(), |end| at + end + random.below(2));
                text.replace_range(at..end, "");
            }
            _ => {
                let other = text.floor_char_boundary(random.below(most + 1));
                let word: String = text[other..]
                    .chars()
                    .skip_while(|sign| !is_part(*sign))
                    .take_while(|sign| is_part(*sign))
                    .collect();
                text.replace_range(from..to, &word);
            }
        }
    }
    text
}

#[test]
fn a_text_says_the_same_as_its_syntax_tree() {
    const MODULE: &str = r#"#!/usr/bin/env node
// It isn't code, and neither is import './comment'.
'use strict'
import './styles.css'
import total, { type Cart, price as cost } from "./cart";
import type { Row } from './row'
import * as shop from './shop';
import {
  // Not './none', and { not this.
  first,
  second as other,
} from '../lists'
import type from './type'

export * from './everything'
export * as names from './names';
export type { Shape } from "./shape";
export { first, other }
export { kind } from './kinds'

/** An import from the shop. */
export function make<T extends Row>(one: T, ...more: Cart[]): [T, { from: string }] {
  if (more.length > 1) return shop.make(one)
  return [one, { from: 'here' }]
}
export default class Import { type = import.meta.url }
const text = `It's { ${total} }`;
"#;
    let random = &mut Random(3);
    let mut sure = 0;
    for name in ["/a.ts", "/a.tsx", "/a.d.ts"] {
        for number in 0..400 {
            let text = if number == 0 {
                MODULE.to_owned()
            } else {
                edited(random, MODULE)
            };
            let both = asked(name, &text);
            sure += usize::from(both.is_some());
            if let Some([ours, theirs]) = both {
                assert_eq!(ours, theirs, "{name} {text}");
            }
        }
    }
    assert!(sure > 100, "{sure}");
}
