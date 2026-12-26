//! Looks after this process itself.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::limits::Bounds;
use crate::process::{LOOK, Programs};
use crate::system::{nobody_reads, own_memory};
use crate::{Reason, Refusal};

/// So long may a question go on after its end, to say by itself why.
const GRACE: Duration = Duration::from_secs(1);

pub(crate) fn guard(
    bounds: Bounds,
    programs: Arc<Programs>,
    stop: impl FnOnce(Refusal) + Send + 'static,
) {
    thread::spawn(move || {
        let mut end = None;
        loop {
            thread::sleep(LOOK);
            let limit = bounds.limits().memory_mb;
            let mb = u32::try_from(own_memory() / 1024 / 1024).unwrap_or(u32::MAX);
            programs.weigh(mb);
            let is_too_large = mb > limit;
            if is_too_large {
                let message = format!("`oma-code` needs more than {limit} MB");
                bounds.end(Refusal::new(Reason::MemoryLimit, message));
            }
            if !bounds.is_answered() && nobody_reads() {
                bounds.end(Refusal::new(Reason::Cancelled, "nobody reads the answer"));
            }
            if let Err(refusal) = bounds.check() {
                let since = end.get_or_insert_with(Instant::now).elapsed();
                // A compiler in it takes a lot more in a second.
                if is_too_large || since > GRACE {
                    return stop(refusal);
                }
            }
        }
    });
}

/// See [`Context::answer_within`](crate::Context::answer_within).
pub(crate) fn answer_within(
    patience: Duration,
    bounds: Bounds,
    programs: Arc<Programs>,
    say: impl FnOnce(Refusal) + Send + 'static,
) {
    thread::spawn(move || {
        thread::sleep(patience.saturating_sub(bounds.elapsed()));
        if bounds.is_answered() {
            return;
        }
        let seconds = patience.as_secs();
        let late = |message| Refusal::new(Reason::TimeLimit, message);
        let Some(what) = bounds.lasting() else {
            return bounds.end(late(format!("it takes longer than {seconds} s")));
        };
        let what = format!("{what}, and that takes longer than {seconds} s");
        if programs.may_stay() {
            bounds.set_answered();
            let message = format!("{what}. It goes on with that, so ask again in a minute");
            say(late(message));
        } else {
            let message = format!("{what}. Another question is at it, so ask again in a minute");
            bounds.end(late(message));
        }
    });
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;
    use std::sync::mpsc;

    use super::*;
    use crate::memory::Budget;
    use crate::testing::{Project, helper, wait_until, work};
    use crate::{Context, Limits, Root, Tools, spawn};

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
        let context = Context::new(root, Tools::in_folder(folder), limits);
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

    #[test]
    fn too_much_memory_is_the_end_at_once() {
        let (tell, told) = mpsc::channel();
        let [no_time, no_memory] = [(1000, 0), (0, 60)].map(|(memory_mb, seconds)| Limits {
            memory_mb,
            time: Duration::from_secs(seconds),
        });
        for limits in [no_time, no_memory] {
            let tell = tell.clone();
            let stop = move |refusal: Refusal| tell.send(refusal.reason).unwrap();
            guard(Bounds::new(limits), Arc::default(), stop);
        }
        // The other one can still say by itself why it ends.
        assert_eq!(told.recv(), Ok(Reason::MemoryLimit));
        assert_eq!(told.recv(), Ok(Reason::TimeLimit));
    }

    #[test]
    fn a_caller_who_cannot_wait_any_longer() {
        let project = Project::new(&[]);
        let programs = || {
            let budget = Budget::new(project.root().path().to_path_buf(), 100);
            Arc::new(Programs::of(budget))
        };
        // What the caller hears, and why the question is over.
        let ask = |bounds: Bounds, programs: &Arc<Programs>| {
            let (tell, told) = mpsc::channel();
            let say = move |refusal| tell.send(refusal).unwrap();
            answer_within(Duration::ZERO, bounds.clone(), programs.clone(), say);
            let message = |refusal: Refusal| refusal.message;
            (told.recv().ok().map(message), bounds.over().map(message))
        };
        let lasting = || {
            let bounds = Bounds::new(Limits::default());
            bounds.set_lasting("it learns");
            bounds
        };
        let (one, other) = (programs(), programs());
        let text = |text: &str| Some(text.to_owned());

        let over = ask(Bounds::new(Limits::default()), &one);
        assert_eq!(over, (None, text("it takes longer than 0 s")));
        let goes_on = "it learns, and that takes longer than 0 s. It goes on with that, so ask again in a minute";
        let bounds = lasting();
        assert_eq!(ask(bounds.clone(), &one), (text(goes_on), None));
        assert!(bounds.is_answered());
        // Only one process goes on at a time.
        let also = "it learns, and that takes longer than 0 s. Another question is at it, so ask again in a minute";
        assert_eq!(ask(lasting(), &other), (None, text(also)));
        // This one has its answer and tidies up.
        assert_eq!(ask(bounds, &one), (None, None));
    }
}
