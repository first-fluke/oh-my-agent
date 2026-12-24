//! Reads every Dart file below the folders on the command line and names what the parser does not
//! understand. It ends with 1 when there is something.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use oma_code_core::SourceText;
use oma_code_dart::syntax::arena::Arena;
use oma_code_dart::syntax::parser::{self, Need};

fn main() -> ExitCode {
    let mut files = Vec::new();
    for folder in std::env::args_os().skip(1) {
        collect(Path::new(&folder), &mut files);
    }
    files.sort();
    let mut bytes = 0;
    let mut time = Duration::ZERO;
    let mut broken = 0;
    for path in &files {
        let Ok(content) = std::fs::read(path) else {
            println!("{}: cannot be read", path.display());
            broken += 1;
            continue;
        };
        let text = SourceText::from_bytes(content);
        bytes += text.as_str().len();
        let arena = Arena::default();
        let begin = Instant::now();
        let parsed = parser::file(&arena, 0, text.as_str(), Need::All);
        time += begin.elapsed();
        for mistake in parsed.mistakes {
            let at = text.position(mistake.at as usize);
            println!("{}:{at}: expected {}", path.display(), mistake.expected);
        }
        let own = |place: u32| {
            !parsed
                .mistakes
                .iter()
                .any(|m| m.start <= place && place < m.end)
        };
        for (place, _) in parsed.lost.iter().filter(|lost| own(lost.0)) {
            let at = text.position(*place as usize);
            println!("{}:{at}: a name was passed over", path.display());
        }
        broken += usize::from(!parsed.mistakes.is_empty() || !parsed.lost.is_empty());
    }
    println!(
        "{} files, {} KB, {:.0} ms, {broken} not understood",
        files.len(),
        bytes / 1024,
        time.as_secs_f64() * 1000.0
    );
    ExitCode::from(u8::from(broken > 0))
}

fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_symlink()) {
                collect(&entry.path(), files);
            }
        }
    } else if path
        .extension()
        .is_some_and(|extension| extension == "dart")
    {
        files.push(path.to_owned());
    }
}
