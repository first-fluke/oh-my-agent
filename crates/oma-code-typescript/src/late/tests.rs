use oma_code_core::testing::Project;

use super::*;
use crate::disk::{Disk, join};
use crate::engine::{Engine, Load};
use crate::given::Files;

/// The checker needs all of these files for one name, and asks for one after the other. Of a small module it gets no more than that.
#[test]
fn many_files_behind_one() {
    let mut all = String::from("import './other';\n");
    let mut texts = vec![
        (
            "tsconfig.json".to_owned(),
            r#"{"files": ["all.ts", "few.ts", "a.ts"]}"#,
        ),
        ("a.ts".to_owned(), "import { price } from './all';"),
        ("other.ts".to_owned(), ""),
        ("deep.ts".to_owned(), "export const price = 1;"),
        (
            "few.ts".to_owned(),
            "export * from './other'; export * from './deep';",
        ),
    ];
    for number in 0..FEW {
        all += &format!("export * from './{number}';\n");
        let text = if number == 0 {
            "export * from './deep';"
        } else {
            ""
        };
        texts.push((format!("{number}.ts"), text));
    }
    texts.push(("all.ts".to_owned(), &all));
    let texts: Vec<_> = texts.iter().map(|(name, text)| (&**name, *text)).collect();
    let project = Project::new(&texts);
    let context = project.context();
    let disk = Disk::new(&context);
    let files = Arc::new(Files::new(&context, disk.folders()));
    let engine = Engine::start(&context, &files, 25).unwrap();
    let options = |name: &str| {
        let file_name = join(disk.root(), name);
        SourceFileParseOptions {
            path: tspath::to_path(&file_name, disk.root(), files.is_exact()),
            file_name,
            ..SourceFileParseOptions::default()
        }
    };
    let own = texts[1..].iter().map(|(name, _)| options(name));
    let rest = Rest {
        files: own.map(|one| (one.path, one.file_name.into())).collect(),
        ..Rest::default()
    };
    let [asked, few, all] = ["a.ts", "few.ts", "all.ts"].map(|name| options(name).file_name);
    let demand = Demand {
        files: vec![all.clone(), few.clone(), asked.clone()],
        asked: [asked].into_iter().collect(),
        rest: Some(Arc::new(rest)),
    };
    let config = join(disk.root(), "tsconfig.json");
    let loaded = engine.load(&config, Load::Demanded(Arc::new(demand)));
    let loaded = loaded.unwrap().unwrap();
    let late = loaded.late.unwrap();
    // So many files are parsed after somebody has asked for one that this module imports.
    let parsed = |passing: &str, name: &str| {
        let passing = loaded.program.get_source_file(passing).unwrap();
        let mut imports = passing.imports().iter();
        let at = imports.find(|at| at.text() == name).unwrap();
        let mode = Asked::get_mode_for_usage_location(late, passing, *at);
        late.get_resolved_module(passing, name, mode).unwrap();
        let known = |(name, _): &&(&str, &str)| late.sources.known(&options(name)).is_some();
        texts.iter().filter(known).count()
    };
    assert_eq!(parsed(&few, "./other"), 3);
    assert_eq!(parsed(&all, "./other"), 3);
    assert_eq!(parsed(&all, "./1"), 3 + FEW + 1);
    assert!(!late.has_come());
}
