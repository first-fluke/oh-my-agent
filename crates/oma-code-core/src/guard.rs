//! Looks after this process itself.

use std::thread;
use std::time::{Duration, Instant};

use crate::limits::Bounds;
use crate::process::LOOK;
use crate::system::own_memory;
use crate::{Reason, Refusal};

/// So long may a question go on after its end, to say by itself why.
const GRACE: Duration = Duration::from_secs(1);

pub(crate) fn guard(bounds: Bounds, stop: impl FnOnce(Refusal) + Send + 'static) {
    thread::spawn(move || {
        let mut end = None;
        loop {
            thread::sleep(LOOK);
            let limit = bounds.limits().memory_mb;
            if own_memory() / 1024 / 1024 > u64::from(limit) {
                let message = format!("`oma-code` needs more than {limit} MB");
                bounds.end(Refusal::new(Reason::MemoryLimit, message));
            }
            if let Err(refusal) = bounds.check()
                && end.get_or_insert_with(Instant::now).elapsed() > GRACE
            {
                return stop(refusal);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{helper, work};
    use crate::{Cancel, Context, Limits, Root, Tools};

    /// Work that never asks whether it may go on.
    #[test]
    fn never_ends() {
        let Some(work) = work() else {
            return;
        };
        let folder = std::env::temp_dir();
        let limits = Limits {
            memory_mb: 200,
            time: Duration::from_millis(if work == "eat" { 60_000 } else { 100 }),
        };
        let root = Root::open(&folder).unwrap();
        let context = Context::new(root, Tools::in_folder(folder), limits, Cancel::default());
        context.guard(|refusal| {
            println!("{refusal}");
            std::process::exit(7);
        });
        let mut eaten = Vec::new();
        loop {
            if work == "eat" && eaten.len() < 300 {
                eaten.push(vec![1_u8; 1024 * 1024]);
            }
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn a_process_that_does_not_end_by_itself() {
        let limits = [
            ("spin", "it takes longer than 0 s"),
            ("eat", "`oma-code` needs more than 200 MB"),
        ];
        for (work, why) in limits {
            let output = helper("guard::tests::never_ends", work).output().unwrap();
            assert_eq!(output.status.code(), Some(7));
            let said = String::from_utf8(output.stdout).unwrap();
            assert!(said.contains(why), "{said}");
        }
    }
}
