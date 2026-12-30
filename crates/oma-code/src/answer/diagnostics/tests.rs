use std::sync::Mutex;

use oma_code_core::testing::Project;
use serde_json::{Value, json};

use super::*;
use crate::answer::tests::{LOOKS, Toy, ask};
use crate::answer::{Experts, answer, without_end};

/// The question with the texts that files had before.
fn since(paths: &[&str], before: &[(&str, Option<&str>)]) -> Value {
    let before = before.iter();
    let before = before.map(|(path, text)| json!({"path": path, "text": text}));
    json!({
        "operation": "diagnostics",
        "paths": paths,
        "baseline": before.collect::<Vec<_>>(),
        "dependents": true,
    })
}

/// The places of the answer, with a star for those that nobody asked about.
fn found(reply: &Value) -> Vec<String> {
    let list = if reply["status"] == "complete" {
        "result"
    } else {
        "partial"
    };
    let list = reply[list].as_array().unwrap().iter();
    let show = |one: &Value| {
        let star = if one["elsewhere"] == true { "*" } else { "" };
        format!("{star}{}:{}", one["path"].as_str().unwrap(), one["line"])
    };
    list.map(show).collect()
}

/// What is open: the file, why, and the message.
fn open(reply: &Value) -> Vec<String> {
    let text = |one: &Value, field: &str| one[field].as_str().unwrap().to_owned();
    let show = |one: &Value| {
        ["path", "why", "message"]
            .map(|field| text(one, field))
            .join(": ")
    };
    reply["open"]
        .as_array()
        .map_or(Vec::new(), |open| open.iter().map(show).collect())
}

fn text(reply: &Value) -> &str {
    reply["elsewhere"]["text"].as_str().unwrap_or("nothing")
}

/// A cart with another method than before, and four files that use one of the two.
fn shop() -> Project {
    Project::new(&[
        ("cart.py", "def sum"),
        ("both.py", "wants gone.py tax\nwants cart.py total"),
        ("new.py", "wants cart.py sum"),
        ("old.py", "wants cart.py total"),
        ("wrong.py", "wrong"),
    ])
}

#[test]
fn what_a_change_breaks() {
    let shop = shop();
    LOOKS.take();
    let reply = ask(
        &shop,
        since(&["cart.py"], &[("cart.py", Some("def total"))]),
    );
    // The first line of `both.py` was wrong before, too, and nobody uses what stands in `wrong.py`.
    assert_eq!(reply["status"], "complete", "{reply}");
    assert_eq!(found(&reply), ["*both.py:2", "*old.py:1"]);
    assert_eq!(reply["elsewhere"]["files"], 3);
    let expected = "This change also breaks 2 other files that use what has changed: 2 new errors, the nearest first:\n\
        error 7: bad.\n  both.py:2\n  old.py:1";
    assert_eq!(text(&reply), expected);
    // Only those with an error need a look at the time before.
    let looks = [
        ["cart.py", ""],
        ["both.py new.py old.py", ""],
        ["both.py old.py", "cart.py"],
    ];
    assert_eq!(LOOKS.take(), looks);
}

#[test]
fn a_requested_user_is_checked_once() {
    let question = since(&["cart.py", "old.py"], &[("cart.py", Some("def total"))]);
    let reply = ask(&shop(), question);
    assert_eq!(found(&reply), ["old.py:1", "*both.py:2"]);
    assert_eq!(reply["elsewhere"]["files"], 2);
}

#[test]
fn an_uncertain_comparison_cannot_prove_an_error_is_new() {
    for why in ["# excluded before", "# unknown"] {
        let shop = shop();
        shop.write("old.py", &format!("{why}\nwants cart.py total"));
        let question = since(&["cart.py"], &[("cart.py", Some("def total"))]);
        let reply = ask(&shop, question);
        assert_eq!(found(&reply), ["*both.py:2"]);
        assert_eq!(reply["open"][0]["path"], "old.py");
    }
}

#[test]
fn a_failure_in_one_language_leaves_the_next_one_its_turn() {
    let shop = shop();
    shop.write("page.ts", "# nobody\nwants cart.ts total");
    let question = since(
        &[],
        &[
            ("cart.ts", Some("def total")),
            ("cart.py", Some("def total")),
        ],
    );
    let reply = ask(&shop, question);
    assert_eq!(found(&reply), ["*both.py:2", "*old.py:1"]);
    assert_eq!(open(&reply), ["page.ts: missing: it is not here"]);
}

/// The most frequent change is one inside of a body.
#[test]
fn a_change_that_nobody_can_see() {
    let shop = shop();
    LOOKS.take();
    let reply = ask(
        &shop,
        since(&["cart.py"], &[("cart.py", Some("def sum\nother"))]),
    );
    assert_eq!(reply["status"], "complete", "{reply}");
    assert_eq!(reply["elsewhere"], json!({"files": 0}));
    assert_eq!(LOOKS.take(), [["cart.py", ""]]);
    // Without the field nobody looks at others, and the answer does not speak of them.
    let mut alone = since(&["cart.py"], &[("cart.py", Some("def total"))]);
    alone["dependents"] = false.into();
    assert_eq!(
        ask(&shop, alone),
        json!({"status": "complete", "result": []})
    );
}

/// Who asks without earlier texts wants to know what is wrong in the files that use something of these.
#[test]
fn without_a_state_before() {
    let question = json!({"operation": "diagnostics", "paths": ["cart.py"], "dependents": true});
    let reply = ask(&shop(), question);
    assert_eq!(reply["status"], "complete", "{reply}");
    assert_eq!(found(&reply), ["*both.py:1", "*both.py:2", "*old.py:1"]);
    assert!(
        text(&reply).starts_with("Found 3 errors in 2 other files that use something of these, ")
    );
}

#[test]
fn a_file_that_is_gone_and_one_that_is_new() {
    let shop = shop();
    shop.write("user.py", "wants tax.py rate");
    let gone = ("tax.py", Some("def rate"));
    let looks = [["user.py", ""], ["user.py", "tax.py"]];
    for paths in [&[][..], &["tax.py"]] {
        LOOKS.take();
        let reply = ask(&shop, since(paths, &[gone]));
        assert_eq!(reply["status"], "complete", "{reply}");
        assert_eq!(found(&reply), ["*user.py:1"]);
        assert_eq!(LOOKS.take(), looks);
    }
    // It has moved, and one of its users knows that.
    shop.write("rates.py", "def rate");
    shop.write("other.py", "wants rates.py rate\nwrong");
    LOOKS.take();
    let reply = ask(&shop, since(&["rates.py"], &[gone, ("rates.py", None)]));
    assert_eq!(found(&reply), ["*user.py:1"]);
    let both = "other.py user.py";
    let looks = [["rates.py", ""], [both, ""], [both, "rates.py tax.py"]];
    assert_eq!(LOOKS.take(), looks);
    // Nothing has happened to these.
    let same = since(
        &["cart.py"],
        &[("cart.py", Some("def sum")), ("never.py", None)],
    );
    assert_eq!(ask(&shop, same)["elsewhere"], json!({"files": 0}));
}

/// The state before is that of all files together, and after a look at it the compiler has to forget it again.
#[test]
fn a_change_of_several_files() {
    let shop = shop();
    // It was changed together with the cart, and uses the new name.
    shop.write("page.py", "wants cart.py sum\nwrong\nwrong");
    let before = [
        ("cart.py", Some("def total")),
        ("page.py", Some("wants cart.py total\nwrong")),
    ];
    LOOKS.take();
    let reply = ask(&shop, since(&["cart.py"], &before));
    assert_eq!(found(&reply), ["page.py:3", "*both.py:2", "*old.py:1"]);
    let looks = [
        ["cart.py page.py", ""],
        ["page.py", "cart.py page.py"],
        ["both.py new.py old.py", "cart.py page.py"],
        ["both.py old.py", "cart.py page.py"],
    ];
    assert_eq!(LOOKS.take(), looks);
}

/// The limit is one for what the question is about.
#[test]
fn what_a_limit_leaves_out() {
    let shop = shop();
    shop.write("cart.py", "def sum\nwrong 1\nwrong 2\ncareful\n");
    let mut question = since(&["cart.py"], &[("cart.py", Some("def total"))]);
    question["limit"] = 1.into();
    question["severity"] = "warning".into();
    let reply = ask(&shop, question);
    assert_eq!(
        (&reply["status"], &reply["omitted"]),
        (&json!("incomplete"), &json!(2))
    );
    assert_eq!(found(&reply), ["cart.py:2", "*both.py:2", "*old.py:1"]);
    assert_eq!(open(&reply), [] as [&str; 0]);
}

/// What is wrong in the files of the question is told all the same.
#[test]
fn when_there_is_no_time() {
    let shop = shop();
    shop.write("cart.py", "def sum\nwrong");
    let mut question = since(&["cart.py"], &[("cart.py", Some("def total"))]);
    question["withinMs"] = 0.into();
    LOOKS.take();
    let reply = ask(&shop, question);
    assert_eq!(found(&reply), ["cart.py:2"]);
    let late = "cart.py: late: there was no time left to find all files that use cart.py";
    assert_eq!(open(&reply), [late]);
    let expected = "There was no time left to find all files that use what has changed.";
    assert_eq!(text(&reply), expected);
    assert_eq!(LOOKS.take(), [["cart.py", ""], ["cart.py", "cart.py"]]);
}

/// The compiler has its first look meanwhile. When this computer is slow, the search waits until that is done.
#[test]
fn a_search_beside_that_begins_too_late() {
    let shop = shop();
    let question = since(&["cart.py"], &[("cart.py", Some("def total"))]);
    let question = serde_json::from_value(question).unwrap();
    let mut context = shop.context();
    let usual = Toy.engine(Language::Python).limits(Operation::Diagnostics);
    context.has_waited(usual.time / 4);
    let reply = answer(&question, &mut context, &Toy, None, &|_, _| {});
    let reply = serde_json::to_value(reply).unwrap();
    assert_eq!(reply["status"], "complete", "{reply}");
    assert_eq!(found(&reply), ["*both.py:2", "*old.py:1"]);
}

/// Nobody has asked about these files, so what cannot be known of them takes no answer away.
#[test]
fn a_compiler_that_does_not_come_to_the_end() {
    let shop = shop();
    let question = since(&["cart.py"], &[("cart.py", Some("def total"))]);
    // The settings leave this one out. It is no user, and no surprise.
    shop.write("new.py", "# excluded\nwants cart.py sum");
    let reply = ask(&shop, question.clone());
    assert_eq!(
        (&reply["status"], &reply["elsewhere"]["files"]),
        (&json!("complete"), &json!(2))
    );

    shop.write("cart.py", "def sum\nwrong");
    shop.write("new.py", "# nobody\nwants cart.py sum");
    let reply = ask(&shop, question.clone());
    assert_eq!(found(&reply), ["cart.py:2"]);
    let why =
        ["both.py", "new.py", "old.py"].map(|file| format!("{file}: missing: it is not here"));
    assert_eq!(open(&reply), why);

    shop.write("new.py", "# panic\nwants cart.py sum");
    let reply = ask(&shop, question);
    assert_eq!(found(&reply), ["cart.py:2"]);
    assert_eq!(open(&reply).len(), 1);
    let note = reply["note"].as_str().unwrap();
    assert_eq!(note, "a mistake in oma-code: it cannot go on");
}

/// The files of the question come first in all languages.
#[test]
fn several_languages() {
    let shop = shop();
    shop.write("cart.ts", "def sum\nwrong");
    shop.write("page.ts", "wants cart.ts total");
    shop.write("cart.dart", "def sum");
    shop.write("data.json", "[]");
    let before = ["cart.py", "cart.ts", "cart.dart"].map(|file| (file, Some("def total")));
    let mut question = since(&["cart.py", "cart.ts", "cart.dart"], &before);
    LOOKS.take();
    let reply = ask(&shop, question.clone());
    assert_eq!(
        found(&reply),
        ["cart.ts:2", "*page.ts:1", "*both.py:2", "*old.py:1"]
    );
    assert_eq!(open(&reply), ["cart.dart: undecided: who uses it?"]);
    let looks = [
        ["cart.ts", ""],
        ["cart.ts", "cart.ts"],
        ["cart.py", ""],
        ["cart.dart", ""],
        ["page.ts", ""],
        ["page.ts", "cart.ts"],
        ["both.py new.py old.py", ""],
        ["both.py old.py", "cart.py"],
    ];
    assert_eq!(LOOKS.take(), looks);

    // A compiler that is not there takes nothing away from the others.
    shop.write("cart.dart", "# nobody\ndef sum");
    let reply = ask(&shop, question.clone());
    assert_eq!(found(&reply).len(), 4);
    assert_eq!(open(&reply), ["cart.dart: missing: it is not here"]);

    // What no compiler looks at can be read by others all the same.
    question["paths"] = json!(["cart.py"]);
    question["baseline"] = json!([{"path": "data.json", "text": "{}"}]);
    let reply = ask(&shop, question.clone());
    let unknown = "data.json: undecided: nobody here knows which files use data.json";
    assert_eq!(open(&reply), [unknown]);
    assert_eq!(found(&reply), [] as [&str; 0]);
}

/// Each time there is more to say, somebody hears it.
#[test]
fn the_best_answer_so_far() {
    let shop = shop();
    shop.write("cart.py", "def sum\nwrong");
    let question = since(&["cart.py"], &[("cart.py", Some("def total"))]);
    let question = serde_json::from_value(question).unwrap();
    let heard = Mutex::new(Vec::new());
    let early = |reply: Reply<Results>, _: Duration| {
        let reply = serde_json::to_value(reply).unwrap();
        heard
            .lock()
            .unwrap()
            .push((found(&reply).len(), open(&reply)));
    };
    let last = answer(&question, &mut shop.context(), &Toy, None, &early);
    let last = serde_json::to_value(last).unwrap();
    let expected: [(_, Vec<String>); 4] = [
        (1, vec!["cart.py: late: there was no time left to find all files that use cart.py".into()]),
        (1, vec!["both.py: late: there was no time left to look at both.py and 2 more files".into()]),
        (1, vec!["both.py: late: there was no time left to find out what is new among the errors in both.py and 1 more file".into()]),
        (3, vec![]),
    ];
    assert_eq!(heard.into_inner().unwrap(), expected);
    assert_eq!(
        (found(&last).len(), &last["status"]),
        (3, &json!("complete"))
    );
}

/// There can be thousands of them, so one entry stands for all with the same reason.
#[test]
fn what_there_was_no_time_for() {
    let path = |path: &str| ProjectPath::new(path).unwrap();
    let mut known = Known {
        waiting: vec![path("cart.py")],
        ..Known::default()
    };
    let (seen, unseen, undecided) = (State::Seen, State::Unseen, State::Undecided);
    let states = [&seen, &undecided, &unseen, &undecided, &unseen, &unseen];
    for (file, state) in ["a.py", "b.py", "c.py", "d.py", "e.py", "f.py"]
        .into_iter()
        .zip(states)
    {
        known.users.push(path(file));
        known.set(&path(file), state.clone());
    }
    let late = known.late().into_iter().map(|one| one.message);
    let expected = [
        "there was no time left to find all files that use cart.py",
        "there was no time left to find out what is new among the errors in b.py and 1 more file",
        "there was no time left to look at c.py and 2 more files",
    ];
    assert_eq!(late.collect::<Vec<_>>(), expected);
}

/// Whoever hears of the missing files has to know when it was not the time that ran out.
#[test]
fn an_answer_that_nobody_could_finish() {
    let end = |reason, early: Option<&str>| {
        let early = early.map(|note| Reply::Complete {
            result: Results::Diagnostics(vec![]),
            about: About {
                note: (!note.is_empty()).then(|| note.to_owned()),
                ..About::default()
            },
        });
        let refusal = Refusal::new(reason, "it needs too much");
        serde_json::to_value(without_end(refusal, early)).unwrap()
    };
    let reply = |more: Value| {
        let mut reply = json!({"status": "complete", "result": []});
        let fields = more.as_object().unwrap().clone();
        reply.as_object_mut().unwrap().extend(fields);
        reply
    };
    assert_eq!(end(Reason::TimeLimit, Some("")), reply(json!({})));
    let much = json!({"note": "it needs too much"});
    assert_eq!(end(Reason::MemoryLimit, Some("")), reply(much));
    let both = json!({"note": "it is about both; it needs too much"});
    assert_eq!(
        end(Reason::MemoryLimit, Some("it is about both")),
        reply(both)
    );
    let refused =
        json!({"status": "refused", "reason": "memoryLimit", "message": "it needs too much"});
    assert_eq!(end(Reason::MemoryLimit, None), refused);
}

#[test]
fn how_many_files_fit() {
    let ms = Duration::from_millis;
    assert_eq!(fitting(None, ms(1)), FIRST);
    assert_eq!(fitting(None, ms(0)), 0);
    let last = Some((24, ms(400)));
    // The same time goes into a look at the state before.
    assert_eq!(fitting(last, ms(800)), 24);
    assert_eq!(fitting(last, ms(200)), 6);
    assert_eq!(fitting(last, ms(10)), 0);
    assert_eq!(fitting(last, ms(60_000)), 24 * GROWTH);
    assert_eq!(fitting(Some((24, ms(0))), ms(1)), 12);
}
