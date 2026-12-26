use std::fs::File;
use std::io::{Read, Write};

use super::*;
use crate::testing::{self, Project, is_locked, wait_until};
use crate::{Context, Limits, ProjectPath, Root, Tools};

fn helper(work: &str) -> Command {
    testing::helper("process::tests::does_what_a_test_wants", work)
}

#[test]
fn does_what_a_test_wants() {
    let Some(work) = testing::work() else {
        return;
    };
    let (work, with) = work.split_once(' ').unwrap_or((&work, ""));
    // None of these notices that nobody needs it any more.
    let for_ever = || loop {
        thread::sleep(Duration::from_secs(60));
    };
    match work {
        "copy" => {
            std::io::copy(&mut std::io::stdin(), &mut std::io::stdout()).unwrap();
        }
        "tell-variables" => {
            for (name, _) in std::env::vars_os() {
                println!("{}", name.display());
            }
        }
        "lock" => {
            let file = File::create(with).unwrap();
            file.lock().unwrap();
            for_ever();
        }
        "start-lock" => {
            let mut child = helper(&format!("lock {with}")).spawn().unwrap();
            child.wait().unwrap();
        }
        "start-lock-and-end" => {
            let mut child = helper(&format!("lock {with}")).spawn().unwrap();
            wait_until("the lock is taken", || is_locked(with));
            assert!(child.try_wait().unwrap().is_none());
        }
        "ask" => {
            // The project of the test, because nobody would remove one of our own.
            let folder = Path::new(with).parent().unwrap();
            let tools = Tools::in_folder(folder);
            let context = Context::new(Root::open(folder).unwrap(), tools, Limits::default());
            let _started = context
                .start(helper(&format!("start-lock {with}")), 1)
                .unwrap();
            for_ever();
        }
        "eat" => {
            let mut eaten = Vec::new();
            for _ in 0..with.parse().unwrap() {
                eaten.push(vec![1_u8; 1024 * 1024]);
                thread::sleep(Duration::from_millis(1));
            }
            for_ever();
        }
        "complain" => {
            let long = "-".repeat(5000);
            eprint!("first words {long} last words");
            std::process::exit(3);
        }
        _ => panic!("nobody knows how to {work}"),
    }
}

fn file_in(project: &Project) -> String {
    let file = project.root().absolute(&ProjectPath::new("lock").unwrap());
    file.to_str().unwrap().to_owned()
}

fn read_all(started: &mut Started) -> String {
    let mut text = String::new();
    started.output.read_to_string(&mut text).unwrap();
    text
}

#[test]
fn a_program_answers_over_its_pipes() {
    let project = Project::new(&[]);
    let mut started = project.context().start(helper("copy"), 1).unwrap();
    started.input.write_all(b"one\n").unwrap();
    drop(started.input);
    let mut answer = String::new();
    started.output.read_to_string(&mut answer).unwrap();
    assert!(answer.contains("one\n"), "{answer}");
}

/// Every other variable of ours is there: a program can need it.
#[test]
fn a_program_does_not_get_a_slow_allocator() {
    let project = Project::new(&[]);
    let mut program = helper("tell-variables");
    program.env("MallocNanoZone", "0").env("MallocOther", "0");
    let mut started = project.context().start(program, 1).unwrap();
    let names = read_all(&mut started);
    assert!(names.contains("MallocOther"), "{names}");
    assert!(!names.contains("MallocNanoZone"), "{names}");
}

#[test]
fn a_program_ends_when_it_is_dropped() {
    let project = Project::new(&[]);
    let file = file_in(&project);
    let context = project.context();
    let mut started = context
        .start(helper(&format!("start-lock {file}")), 1)
        .unwrap();
    wait_until("the lock is taken", || is_locked(&file));
    drop(started.process);
    // What it has started ends with it.
    wait_until("the lock is free", || !is_locked(&file));
    started.output.read_to_end(&mut Vec::new()).unwrap();
    assert!(started.input.write_all(&[b'x'; 1 << 20]).is_err());
    context.finish();
}

#[test]
fn a_program_ends_with_its_owner() {
    let project = Project::new(&[]);
    let file = file_in(&project);
    let mut owner = helper(&format!("ask {file}"));
    owner
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut owner = spawn(&mut owner).unwrap();
    wait_until("the lock is taken", || is_locked(&file));
    // On every system this is the end that nobody can prepare for.
    owner.kill().unwrap();
    owner.wait().unwrap();
    wait_until("the lock is free", || !is_locked(&file));
}

#[test]
fn what_a_program_leaves_behind_ends_with_it() {
    let project = Project::new(&[]);
    let file = file_in(&project);
    let context = project.context();
    let started = context
        .start(helper(&format!("start-lock-and-end {file}")), 1)
        .unwrap();
    wait_until("it is over", || started.process.end.get().is_some());
    wait_until("the lock is free", || !is_locked(&file));
}

fn limited(project: &Project, memory_mb: u32, time: Duration) -> Context {
    project.context_with(Limits { memory_mb, time })
}

#[test]
fn a_program_that_needs_too_much_memory() {
    let project = Project::new(&[]);
    let context = limited(&project, 100, Duration::from_secs(60));
    let mut started = context.start(helper("eat 5000"), 1).unwrap();
    // The pipe ends with the program.
    read_all(&mut started);
    let refusal = started.process.failure();
    assert_eq!(refusal.reason, Reason::MemoryLimit, "{refusal}");
    assert!(
        refusal.message.ends_with("needs more than 100 MB"),
        "{refusal}"
    );
    assert_eq!(context.check(), Err(refusal.clone()));
    // And nothing more is started for this question.
    assert_eq!(context.start(helper("copy"), 1).unwrap_err(), refusal);
}

#[test]
fn a_program_that_takes_too_long() {
    let project = Project::new(&[]);
    let begin = Instant::now();
    let context = limited(&project, 1000, Duration::from_millis(300));
    let mut started = context.start(helper("copy"), 1).unwrap();
    read_all(&mut started);
    let refusal = started.process.failure();
    assert_eq!(refusal.reason, Reason::TimeLimit, "{refusal}");
    assert!(begin.elapsed() >= Duration::from_millis(300));
}

#[test]
fn a_question_that_nobody_wants_any_more() {
    let project = Project::new(&[]);
    let context = project.context();
    let mut started = context.start(helper("copy"), 1).unwrap();
    let why = Refusal::new(Reason::Cancelled, "nobody reads the answer");
    started.process.bounds.end(why.clone());
    read_all(&mut started);
    assert_eq!(started.process.failure(), why);
}

#[test]
fn a_program_that_fails_says_why() {
    let project = Project::new(&[]);
    let context = project.context();
    let mut started = context.start(helper("complain"), 1).unwrap();
    read_all(&mut started);
    let refusal = started.process.failure();
    assert_eq!(refusal.reason, Reason::EngineFailed);
    let message = refusal.message;
    for part in [": 3: ", "first words", "[…]", "last words"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    assert!(message.len() < 2 * KEPT + 200);
    assert_eq!(context.check(), Ok(()));
}

#[test]
fn a_program_that_does_not_exist() {
    let project = Project::new(&[]);
    let nothing = Command::new("oma-code-no-such-program");
    let refusal = project.context().start(nothing, 1).unwrap_err();
    assert_eq!(refusal.reason, Reason::EngineFailed);
    assert!(refusal.message.contains("oma-code-no-such-program"));
}

/// Two programs of one question never wait for each other's memory.
#[test]
fn a_second_program_does_not_wait() {
    let project = Project::new(&[]);
    let context = project.context();
    let all = context.memory().total_mb;
    let first = context.start(helper("copy"), all).unwrap();
    let second = context.start(helper("copy"), all).unwrap();
    drop((first, second));
    context.finish();
}

#[test]
fn a_program_that_grows_out_of_its_share() {
    let project = Project::new(&[]);
    for (total_mb, stays) in [(100, false), (1000, true)] {
        let programs = Programs::of(Budget::new(project.root().path().to_path_buf(), total_mb));
        let started = programs.start(helper("eat 150"), 60, &Bounds::new(Limits::default()));
        let started = started.unwrap();
        let uses = || started.process.memory.uses.load(Ordering::Relaxed);
        wait_until("it has eaten", || uses() >= 150);
        assert_eq!(started.process.fits(), stays, "{total_mb}");
        assert!(programs.memory().used_mb <= total_mb);
    }
}

#[test]
fn a_program_goes_on_after_the_answer() {
    let project = Project::new(&[]);
    let programs = Programs::of(Budget::new(project.root().path().to_path_buf(), 100));
    let bounds = Bounds::new(Limits::default());
    let started = programs.start(helper("copy"), 60, &bounds).unwrap();
    assert_eq!(programs.memory().used_mb, 60);
    bounds.set_answered();
    wait_until("others get its memory", || programs.memory().used_mb == 0);
    assert!(started.process.end.get().is_none());
}

/// What this process does itself counts like a program: it waits for its turn, grows with the process, and gives
/// everything back.
#[test]
fn our_own_work_has_a_share_like_a_program() {
    let project = Project::new(&[]);
    let programs = Programs::of(Budget::new(project.root().path().to_path_buf(), 200));
    let bounds = Bounds::new(Limits::default());
    let used = || programs.memory().used_mb;
    // Without work of our own nobody asks how large this process is.
    programs.weigh(100);
    assert_eq!(used(), 0);
    let work = programs.work(60, &bounds).unwrap();
    assert_eq!(used(), 60);
    programs.weigh(50);
    assert_eq!(used(), 60);
    programs.weigh(100);
    assert_eq!(used(), 150);
    assert!(work.reserve(200) && used() == 200);

    // Another question waits until it is over.
    let others = Programs::of(Budget::new(project.root().path().to_path_buf(), 200));
    let little_time = Bounds::new(Limits {
        time: Duration::from_millis(100),
        ..Limits::default()
    });
    let refusal = others.work(60, &little_time).unwrap_err();
    assert_eq!(refusal.reason, Reason::Busy);
    drop(work);
    assert_eq!(used(), 0);
    programs.weigh(100);
    assert_eq!(used(), 0);
    assert!(others.work(60, &bounds).is_ok());
}
