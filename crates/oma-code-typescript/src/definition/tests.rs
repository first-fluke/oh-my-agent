//! There are two judges: TypeScript's own language server, which is asked about every word of the trap
//! repositories, and the marks in them, see `traps.rs`. What only the engine does is in the small cases.

mod case;
mod small;
mod uses;

use std::collections::BTreeMap;
use std::fmt::Write;

use oma_code_core::testing::Project as Folder;
use oma_code_core::{Engine, Location, SourceText};

use super::*;
use crate::random::Sample;
use crate::testing::sources;
use crate::traps::{Line, Marks, write};
use crate::{TypeScript, parts};
use case::{Case, NO_LIMITS, answers, cases, is_word_of_language};

/// All words of a file, also those in texts and in comments.
fn words(context: &Context, path: &ProjectPath) -> Vec<Place> {
    let text = context.read(path).unwrap();
    let mut places = Vec::new();
    let mut end = 0;
    for (at, _) in text.as_str().char_indices() {
        let place = Place {
            path: path.clone(),
            at: text.position(at),
        };
        if at >= end
            && let Some(name) = name_at(&text, place.at).filter(|name| name.start == at)
        {
            end = name.end;
            places.push(place);
        }
    }
    places
}

/// Where the thing stands that these marks are about.
fn declared(marks: &Marks) -> Option<Declaration> {
    let place = marks.is.clone()?;
    Some(Declaration {
        path: Location::Project(place.path),
        at: place.at,
    })
}

/// What is wrong in these cases for the language server. Where the engine names more, the marks have to say it, too.
fn wrong(context: &Context, cases: &[Case], marks: &BTreeMap<String, Marks>) -> String {
    let mut marked: BTreeMap<(&Line, &str), BTreeSet<Declaration>> = BTreeMap::new();
    for (key, marks) in marks {
        let Some(declared) = declared(marks) else {
            continue;
        };
        let name = key.rsplit('/').next().unwrap();
        for line in marks.lines("use").chain(marks.lines("more")) {
            let marked = marked.entry((line, name)).or_default();
            marked.insert(declared.clone());
        }
    }
    let is_right = |case: &&Case| {
        let line = (case.place.path.clone(), case.place.at.line());
        let marked = marked.get(&(&line, case.word.as_str()));
        marked.is_some_and(|marked| case.is_marked(marked)) || case.is_right(context)
    };
    let wrong = cases.iter().filter(|case| !is_right(case));
    wrong.map(Case::to_string).collect()
}

/// What is wrong in these cases for the marks: a name in a line that uses a declaration has to lead there, and
/// one in a line about something else may not, unless the language server says so, too. It knows that the key in
/// `wrap(() => ({ title: "" }))` is the one of a `Badge`, and a search for uses does not.
fn unlike(cases: &[Case], marks: &BTreeMap<String, Marks>) -> String {
    let mut lines: BTreeMap<Line, Vec<&Case>> = BTreeMap::new();
    for case in cases {
        let line = (case.place.path.clone(), case.place.at.line());
        lines.entry(line).or_default().push(case);
    }
    let mut out = String::new();
    for (key, marks) in marks {
        let name = key.rsplit('/').next().unwrap();
        let Some(declared) = declared(marks) else {
            continue;
        };
        let there = |line: &Line| {
            let cases = lines.get(line).into_iter().flatten();
            // The mark itself has the name, too.
            let cases = cases.filter(|case| case.word == name && !case.is_comment());
            cases.collect::<Vec<_>>()
        };
        for word in ["use", "more"] {
            for cases in marks.lines(word).map(there) {
                let leads = |case: &&&Case| {
                    let itself = Declaration {
                        path: Location::Project(case.place.path.clone()),
                        at: case.place.at,
                    };
                    // `cart.total` can lead to the key of an object, and only that one to the declaration.
                    let is_between = word == "use" || !case.mine.contains(&itself);
                    case.mine.contains(&declared)
                        || case.open.is_some()
                        || is_between && case.mine == case.theirs
                };
                if !cases.is_empty() && !cases.iter().any(leads) {
                    write!(out, "{word}:{key} {}", cases[0]).unwrap();
                }
            }
        }
        for case in marks.lines("other").flat_map(there) {
            if case.mine.contains(&declared) && !case.theirs.contains(&declared) {
                write!(out, "other:{key} {case}").unwrap();
            }
        }
    }
    out
}

/// Asks about every word: what is wrong for the language server, and what for the marks?
fn judged(text: &str) -> [String; 2] {
    let (folder, marks) = write(text);
    let context = folder.context();
    let files = sources(&context);
    let places = files.iter().flat_map(|file| words(&context, file));
    let cases = cases(&folder, folder.root(), places.collect(), false);
    let found = [wrong(&context, &cases, &marks), unlike(&cases, &marks)];
    context.finish();
    found
}

fn check(text: &str) {
    let wrong = judged(text).concat();
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn everywhere() {
    check(include_str!("../../traps/references.txt"));
}

#[test]
fn everywhere_in_a_repository() {
    check(include_str!("../../traps/repository.txt"));
}

#[test]
fn everywhere_inside_of_a_file() {
    check(include_str!("../../traps/inside.txt"));
    check(include_str!("../../traps/kinds.txt"));
}

#[test]
fn everywhere_with_choices() {
    check(include_str!("../../traps/chosen.txt"));
    check(include_str!("../../traps/walk.txt"));
    each_alone(include_str!("../../traps/chosen.txt"));
}

#[test]
fn everywhere_with_comparisons() {
    check(include_str!("../../traps/compared.txt"));
    check(include_str!("../../traps/joined.txt"));
    each_alone(include_str!("../../traps/compared.txt"));
    each_alone(include_str!("../../traps/joined.txt"));
}

#[test]
fn everywhere_with_types_that_are_alike() {
    check(include_str!("../../traps/alike.txt"));
    each_alone(include_str!("../../traps/alike.txt"));
    check(include_str!("../../traps/order.txt"));
    each_alone(include_str!("../../traps/order.txt"));
}

#[test]
fn everywhere_behind_a_name_from_a_type_that_is_not_known() {
    check(include_str!("../../traps/unseen.txt"));
}

#[test]
fn everywhere_beside_something_that_nobody_finds() {
    check(include_str!("../../traps/unfound.txt"));
}

#[test]
fn everywhere_with_two_underscores() {
    let text = include_str!("../../traps/unseen.txt");
    check(&text.replace("total", "__total"));
}

#[test]
fn everywhere_with_a_part_of_a_union() {
    check(include_str!("../../traps/picked.txt"));
    each_alone(include_str!("../../traps/picked.txt"));
}

#[test]
fn everywhere_with_a_guess() {
    check(include_str!("../../traps/guessed.txt"));
    each_alone(include_str!("../../traps/guessed.txt"));
    check(include_str!("../../traps/indexed.txt"));
    each_alone(include_str!("../../traps/indexed.txt"));
    check(include_str!("../../traps/keyed.txt"));
    each_alone(include_str!("../../traps/keyed.txt"));
}

#[test]
fn everywhere_with_a_key() {
    check(include_str!("../../traps/picked-by-key.txt"));
    each_alone(include_str!("../../traps/picked-by-key.txt"));
    check(include_str!("../../traps/several-keys.txt"));
    each_alone(include_str!("../../traps/several-keys.txt"));
}

#[test]
fn everywhere_without_a_name() {
    check(include_str!("../../traps/nameless.txt"));
    each_alone(include_str!("../../traps/nameless.txt"));
}

#[test]
fn everywhere_that_a_place_decides() {
    check(include_str!("../../traps/in-place.txt"));
    each_alone(include_str!("../../traps/in-place.txt"));
}

#[test]
fn everywhere_in_a_list_that_is_spread() {
    check(include_str!("../../traps/spread.txt"));
    each_alone(include_str!("../../traps/spread.txt"));
}

#[test]
fn everywhere_where_the_compiler_says_nothing() {
    check(include_str!("../../traps/unsaid.txt"));
    each_alone(include_str!("../../traps/unsaid.txt"));
}

#[test]
fn everywhere_together_with_values_of_other_types() {
    check(include_str!("../../traps/together.txt"));
}

/// In most of these lines the server finds nothing but the key itself. There the marks alone say what is right.
#[test]
fn everywhere_beside_a_function() {
    for text in [
        include_str!("../../traps/beside.txt"),
        include_str!("../../traps/facing.txt"),
        include_str!("../../traps/objects.txt"),
        include_str!("../../traps/extends.txt"),
    ] {
        let [_, wrong] = judged(text);
        assert!(wrong.is_empty(), "{wrong}");
    }
}

#[test]
fn everywhere_with_a_type_that_grows() {
    check(include_str!("../../traps/switched.txt"));
    each_alone(include_str!("../../traps/switched.txt"));
}

/// Asks for each marked use alone. The server has to say exactly what the marks say. It cannot do so where only the
/// engine finds the declaration.
fn each_alone(text: &str) {
    let (folder, marks) = write(text);
    let context = folder.context();
    let only_ours: BTreeSet<_> = marks
        .values()
        .flat_map(|marks| marks.lines("more"))
        .collect();
    let mut wanted: BTreeMap<(&Line, &str), BTreeSet<&str>> = BTreeMap::new();
    let mut declared = BTreeMap::new();
    let mut homes: BTreeMap<Line, Vec<&str>> = BTreeMap::new();
    for (key, marks) in &marks {
        let place = marks.is.clone().unwrap();
        let line = (place.path.clone(), place.at.line());
        homes.entry(line).or_default().push(key);
        declared.insert((Location::Project(place.path), place.at), key.as_str());
        for line in marks.lines("use").filter(|line| !only_ours.contains(line)) {
            let name = key.rsplit('/').next().unwrap();
            wanted.entry((line, name)).or_default().insert(key);
        }
    }
    // What leads to a member is a use of those as well that it overrides or that override it, and the definition is only
    // one of them. The line of a declaration says which others belong to it.
    let overrides = |one: &str, other: &str| {
        let mut homes = marks[one].lines("use").filter_map(|line| homes.get(line));
        homes.any(|homes| homes.contains(&other))
    };
    let is_same =
        |one: &str, other: &str| one == other || overrides(one, other) || overrides(other, one);
    let has_all = |some: &BTreeSet<&str>, wanted: &BTreeSet<&str>| {
        let mut wanted = wanted.iter();
        wanted.all(|wanted| some.iter().any(|one| is_same(one, wanted)))
    };
    let places = sources(&context).into_iter();
    let places = places.flat_map(|file| words(&context, &file));
    let is_marked = |place: &Place| {
        let text = context.read(&place.path).unwrap();
        let line = text.line_range(place.at.line()).unwrap();
        let name = name_at(&text, place.at).unwrap();
        let is_code = !text.as_str()[line.start..name.start].contains("//");
        let line = (place.path.clone(), place.at.line());
        is_code && wanted.contains_key(&(&line, &text.as_str()[name]))
    };
    let places: Vec<_> = places.filter(is_marked).collect();
    let cases: Vec<_> = std::thread::scope(|scope| {
        let parts = places.chunks(places.len().div_ceil(4));
        let parts = parts
            .map(|places| scope.spawn(|| cases(&folder, folder.root(), places.to_vec(), true)));
        let parts: Vec<_> = parts.collect();
        let parts = parts.into_iter().map(|part| part.join().unwrap());
        parts.flatten().collect()
    });
    let mut out = wrong(&context, &cases, &marks);
    for case in &cases {
        let line = (case.place.path.clone(), case.place.at.line());
        // For the key in `({ total: sum } = shape)` the server knows only itself.
        let is_key = |one: &Declaration| one.at == case.place.at;
        let found = match case.theirs.iter().all(is_key) {
            true => &case.mine,
            false => &case.theirs,
        };
        let found = found.iter();
        let found = found.map(|one| declared.get(&(one.path.clone(), one.at)).copied());
        let found: Option<BTreeSet<_>> = found.collect();
        let wanted = &wanted[&(&line, case.word.as_str())];
        let is_right = |found| has_all(found, wanted) && has_all(wanted, found);
        if !found.as_ref().is_some_and(is_right) {
            write!(out, "{found:?}, unlike the marks: {case}").unwrap();
        }
    }
    assert!(out.is_empty(), "{out}");
    context.finish();
}

#[test]
fn everywhere_with_expected_types() {
    check(include_str!("../../traps/expected.txt"));
}

#[test]
fn everywhere_with_absent_names() {
    check(include_str!("../../traps/absent.txt"));
}

#[test]
fn everywhere_with_additions() {
    check(include_str!("../../traps/added.txt"));
}

#[test]
fn everywhere_in_tags() {
    check(include_str!("../../traps/tags.txt"));
    check(include_str!("../../traps/told.txt"));
    each_alone(include_str!("../../traps/told.txt"));
}

#[test]
fn everywhere_with_what_a_package_describes_too() {
    check(include_str!("../../traps/described.txt"));
}

#[test]
fn everywhere_with_a_pattern_in_a_config() {
    check(include_str!("../../traps/pattern.txt"));
    each_alone(include_str!("../../traps/pattern.txt"));
}

#[test]
fn everywhere_with_the_same_pattern_in_two_configs() {
    check(include_str!("../../traps/aliases.txt"));
}

#[test]
fn everywhere_with_a_package_for_a_bundler() {
    check(include_str!("../../traps/bundled.txt"));
}

#[test]
fn everywhere_with_a_package_with_an_ending() {
    check(include_str!("../../traps/ending.txt"));
}

/// What a place means does not depend on what else is asked, or in which order.
#[test]
fn alone_and_together() {
    let (folder, _) = write(include_str!("../../traps/references.txt"));
    let ask = |places: &[Place]| {
        let context = folder.context();
        context.set_limits(NO_LIMITS);
        let answers = answers(&context, places);
        context.finish();
        answers
    };
    let context = folder.context();
    let files = sources(&context);
    let places = files.iter().flat_map(|file| words(&context, file));
    let mut places: Vec<_> = places.step_by(5).collect();
    let together = ask(&places);
    for number in (0..places.len()).step_by(places.len() / 10) {
        let place = &places[number..=number];
        assert_eq!(ask(place), together[number..=number], "{}", place[0]);
    }
    places.reverse();
    let mut backwards = ask(&places);
    backwards.reverse();
    places.reverse();
    for (place, (one, other)) in places.iter().zip(together.iter().zip(&backwards)) {
        assert_eq!(one, other, "{place}");
    }
}

fn place(path: &str, line: u32, column: u32) -> Place {
    Place {
        path: ProjectPath::new(path).unwrap(),
        at: Position::new(line, column).unwrap(),
    }
}

/// What nobody can decide does not spoil the rest of the question. And a config that nobody can read is named,
/// because it says where the imports of its files lead.
#[test]
fn places_without_an_answer() {
    let folder = Folder::new(&[
        ("a.ts", "export const total = 1;\n"),
        ("web/tsconfig.json", r#"{"extends": "@base/strict"}"#),
        (
            "web/b.ts",
            "import { total } from \"../a\";\ntotal; gone; lost;\n",
        ),
    ]);
    let context = folder.context();
    let found = TypeScript.definition(
        &context,
        &[
            place("web/b.ts", 2, 1),
            place("web/b.ts", 2, 8),
            place("web/b.ts", 2, 14),
            place("c.ts", 1, 1),
            place("a.ts", 1, 40),
            place("a.ts", 1, 14),
        ],
    );
    let (all, open) = parts(found.unwrap());
    context.finish();
    let total = Declaration {
        path: Location::Project(ProjectPath::new("a.ts").unwrap()),
        at: Position::new(1, 14).unwrap(),
    };
    let mut wanted = vec![Vec::new(); 6];
    wanted[0].push(total.clone());
    wanted[5].push(total);
    assert_eq!(all, wanted);
    let open = open.iter().map(|one| {
        let at = one.at.unwrap();
        format!("{}:{}:{} {:?}", one.path, at.line(), at.column(), one.why)
    });
    let wanted = [
        "web/tsconfig.json:1:13 Missing",
        "web/b.ts:2:8 Missing",
        "web/b.ts:2:14 Missing",
        "c.ts:1:1 Unread",
        "a.ts:1:40 NoName",
    ];
    assert_eq!(open.collect::<Vec<_>>(), wanted);
}

/// Not every disk tells `Cart.ts` from `cart.ts`. There an import can write both.
#[test]
fn the_spelling_of_the_disk() {
    let folder = Folder::new(&[
        ("src/cart.ts", "export const total = 1;\n"),
        ("a.ts", "import { total } from \"./Src/Cart\";\ntotal;\n"),
    ]);
    if !folder.root().path().join("Src/Cart.ts").is_file() {
        return;
    }
    let context = folder.context();
    let (all, open) = answers(&context, &[place("a.ts", 2, 1), place("a.ts", 1, 27)])
        .into_iter()
        .unzip::<_, _, Vec<_>, Vec<_>>();
    context.finish();
    let there = all.iter().flatten().map(|one| match &one.path {
        Location::Project(path) => path.as_str(),
        Location::Outside(_) => "elsewhere",
    });
    assert_eq!(there.collect::<Vec<_>>(), ["src/cart.ts"; 2]);
    assert!(open.iter().all(Option::is_none));
}

#[test]
fn a_place_in_the_library() {
    let folder = Folder::new(&[("tsconfig.json", "{}"), ("a.ts", "[1].map(String);\n")]);
    let context = folder.context();
    let found = definition(&context, &[place("a.ts", 1, 5)]).unwrap();
    let (found, open) = parts(found);
    assert_eq!(open, []);
    let Location::Outside(path) = &found[0][0].path else {
        panic!("{found:?}");
    };
    let line = found[0][0].at.line();
    // What stands in the file is what the answer shows.
    let file = SourceText::new(std::fs::read_to_string(path).unwrap());
    assert!(file.line(line).unwrap().trim_start().starts_with("map<U>("));
    let shown = context.read_outside(path).unwrap();
    assert_eq!(shown.line(line), file.line(line));
}

/// Random words of a real repository, see `random.rs`.
#[test]
#[ignore = "needs a repository in OMA_COMPARE"]
fn random_places() {
    let mut sample = Sample::read();
    let (root, count) = (sample.root.clone(), sample.count);
    let folder = Folder::new(&[]);
    let context = folder.context_in(root.clone());
    let mut files = sources(&context);
    {
        // The language server has one project for all files without a config that are open. So a file can see
        // there what only another one imports.
        let disk = Disk::new(&context);
        let own = Own::new(&disk);
        let configs = Configs::new(&disk, &own, true);
        files.retain(|file| {
            let config = configs.of(file);
            config.is_some_and(|config| configs.contains(&config, &disk.full(file)))
        });
    }
    let mut places = Vec::new();
    while places.len() < count {
        let file = &files[sample.below(files.len())];
        let mut words = words(&context, file);
        words.retain(|place| is_code(&context, place));
        for _ in 0..words.len().min(4) {
            places.push(words.swap_remove(sample.below(words.len())));
        }
    }
    let cases = cases(&folder, &root, places, false);
    let count = |is: &dyn Fn(&Case) -> bool| cases.iter().filter(|case| is(case)).count();
    let same = count(&|case| case.mine == case.theirs && case.open.is_none());
    let open = cases.iter().filter(|case| case.open.is_some());
    let is_nameless = |case: &&Case| {
        let open = case.open.as_ref();
        open.is_some_and(|open| [Why::NoName, Why::Text].contains(&open.why))
    };
    let (nameless, open): (Vec<_>, Vec<_>) = open.partition(is_nameless);
    println!(
        "{} places, {same} the same, {} without a name, {} open",
        cases.len(),
        nameless.len(),
        open.len()
    );
    let show = |cases: Vec<&Case>| cases.into_iter().map(Case::to_string).collect::<String>();
    println!("These are open:\n{}", show(open));
    // An answer may say that it is not complete, but not where a name stands.
    let is_open = |case: &&Case| {
        let open = case.open.as_ref();
        open.is_some_and(|open| open.why != Why::NoName)
    };
    let wrong = cases.iter().filter(|case| !case.is_right(&context));
    let wrong: Vec<_> = wrong.filter(|case| !is_open(case)).collect();
    assert!(wrong.is_empty(), "{}", show(wrong));
    context.finish();
}

/// Is a word more than one of the language or of a comment that has a line of its own?
fn is_code(context: &Context, place: &Place) -> bool {
    let text = context.read(&place.path).unwrap();
    let word = &text.as_str()[name_at(&text, place.at).unwrap()];
    let line = text.line(place.at.line()).unwrap().trim_start();
    !is_word_of_language(word) && !line.starts_with(['/', '*'])
}

#[test]
fn packages_for_definitions_and_for_uses() {
    use oma_code_core::testing::git;
    let project = Folder::new(&[
        (
            "packages/kit/package.json",
            r#"{"name":"@own/kit","main":"./dist/index.js"}"#,
        ),
        ("packages/kit/src/index.ts", "export const total = 1;"),
        ("app/a.ts", "import { total } from '@own/kit';\ntotal;"),
        ("app/b.ts", "import { other } from '@own/other';\nother;"),
        ("packages/other/src/index.ts", "export const other = 2;"),
        ("far/lib/src/index.ts", "export const far = 3;"),
        ("app/c.ts", "import { far } from '@own/far';\nfar;"),
    ]);
    git(&project, "", "init -q");
    git(&project, "", "add .");
    project.write(
        "packages/other/package.json",
        r#"{"name":"@own/other","main":"./dist/index.js"}"#,
    );
    project.write(
        "far/lib/package.json",
        r#"{"name":"@own/far","main":"./dist/index.js"}"#,
    );
    let place = |path| Place {
        path: ProjectPath::new(path).unwrap(),
        at: Position::new(2, 1).unwrap(),
    };
    let context = project.context();
    let places = [place("app/a.ts"), place("app/b.ts")];
    let found = parts(definition(&context, &places).unwrap());
    assert!(!context.is_listed());
    let all = project.context();
    let _ = all.files().unwrap();
    assert_eq!(found, parts(definition(&all, &places).unwrap()));
    let file = |path| Location::Project(ProjectPath::new(path).unwrap());
    assert_eq!(found.0[0][0].path, file("packages/kit/src/index.ts"));
    assert_eq!(found.0[1][0].path, file("packages/other/src/index.ts"));
    let found = parts(meanings(&project.context(), &[place("app/c.ts")]).unwrap());
    assert_eq!(found.0[0][0].path, file("far/lib/src/index.ts"));
}
