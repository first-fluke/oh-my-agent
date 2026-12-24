//! Looks after this process itself.

use std::thread;
use std::time::{Duration, Instant};

use crate::limits::Bounds;
use crate::process::LOOK;
use crate::system::{nobody_reads, own_memory};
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
            if !bounds.is_answered() && nobody_reads() {
                bounds.end(Refusal::new(Reason::Cancelled, "nobody reads the answer"));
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
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;

    use super::*;
    use crate::testing::{helper, wait_until, work};
    use crate::{Cancel, Context, Limits, Root, Tools, spawn};

    /// Work that never asks whether it may go on.
    #[test]
    fn never_ends() {
        let Some(work) = work() else {
            return;
        };
        let folder = std::env::temp_dir();
        let limits = Limits {
            memory_mb: 200,
            time: Duration::from_millis(if work == "spin" { 100 } else { 60_000 }),
        };
        let root = Root::open(&folder).unwrap();
        let context = Context::new(root, Tools::in_folder(folder), limits, Cancel::default());
        context.guard(|refusal| {
            // Not everybody has somebody who reads this.
            let _ = writeln!(std::io::stdout(), "{refusal}");
            std::process::exit(7);
        });
        println!("\nit runs");
        let mut eaten = Vec::new();
        loop {
            if work == "eat" && eaten.len() < 300 {
                eaten.push(vec![1_u8; 1024 * 1024]);
            }
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn a_process_whose_answer_nobody_reads() {
        let mut helper = helper("guard::tests::never_ends", "wait");
        let mut process = spawn(helper.stdout(Stdio::piped())).unwrap();
        let mut output = BufReader::new(process.stdout.take().unwrap()).lines();
        assert!(output.any(|line| line.unwrap() == "it runs"));
        thread::sleep(4 * LOOK);
        assert_eq!(process.try_wait().unwrap(), None);
        // The same happens when the reader is killed.
        drop(output);
        let mut ended = None;
        wait_until("it ends", || {
            ended = process.try_wait().unwrap();
            ended.is_some()
        });
        assert_eq!(ended.unwrap().code(), Some(7));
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
