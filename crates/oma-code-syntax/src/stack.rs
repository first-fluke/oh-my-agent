//! A stack that is large enough for a text.
//!
//! A parser calls itself for whatever lies inside of something else, and so does Rust when it takes a tree apart. When the
//! stack is full, the program ends. Nobody writes such a text, but a program can.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread;

use crate::collect::{Collector, Gap};

/// The stack that every thread of a question has at least.
pub(crate) const ROOM: usize = 64 * 1024 * 1024;

/// Nothing here needs more stack than this for each sign or word of a text. The most is about 820 bytes, for a bracket in a
/// type of TypeScript.
pub(crate) const ROOM_FOR_EACH: usize = 1536;

/// Nobody has a text that needs more. Only what is used of a stack takes memory.
const MOST_ROOM: usize = 64 * 1024 * 1024 * 1024;

/// Lets a language read the text where the stack is large enough for it. When that fails, nothing of the text was understood.
pub(crate) fn with_stack(out: &mut Collector, read: fn(&mut Collector)) {
    let text = out.whole_text();
    let pieces = match text.len() {
        few if few * ROOM_FOR_EACH <= ROOM => few,
        _ => signs_and_words(text),
    };
    let is_read = match pieces.saturating_mul(ROOM_FOR_EACH) {
        ..=ROOM => catch_unwind(AssertUnwindSafe(|| read(out))).is_ok(),
        room if room <= MOST_ROOM => elsewhere(room, out, read),
        _ => false,
    };
    if !is_read {
        out.miss([Gap::new(0..text.len())], false);
    }
}

/// The same on a thread with so much stack. `false`: the system has no such thread, or the parser has failed.
fn elsewhere(room: usize, out: &mut Collector, read: fn(&mut Collector)) -> bool {
    thread::scope(|scope| {
        let thread = thread::Builder::new().stack_size(room);
        let thread = thread.spawn_scoped(scope, || read(out));
        thread.is_ok_and(|thread| thread.join().is_ok())
    })
}

/// A text has at most so many pieces that can lie inside of each other.
fn signs_and_words(text: &str) -> usize {
    let (mut count, mut in_word) = (0, false);
    for byte in text.bytes() {
        let is_word = byte.is_ascii_alphanumeric() || !byte.is_ascii();
        count += usize::from(!byte.is_ascii_whitespace() && !(is_word && in_word));
        in_word = is_word;
    }
    count
}

#[cfg(test)]
mod tests {
    use oma_code_core::{ProjectPath, SourceText};

    use super::*;
    use crate::outline::Outline;

    /// Whatever can lie inside of itself.
    #[test]
    fn a_text_as_deep_as_it_is_long() {
        let forms = [
            ("a.ts", "type A = ", "["),
            ("a.ts", "type A = ", "("),
            ("a.ts", "type A = ", "{a:"),
            ("a.ts", "type A = ", "`${"),
            ("a.ts", "type A = ", "A<"),
            ("a.ts", "type A = ", "keyof "),
            ("a.ts", "type A = ", "a extends a ? a : "),
            ("a.ts", "let a = ", "["),
            ("a.ts", "let a = ", "("),
            ("a.ts", "let a = ", "{a:"),
            ("a.ts", "let a = ", "`${"),
            ("a.ts", "let a = ", "a("),
            ("a.ts", "let a = ", "()=>"),
            ("a.ts", "let a = ", "()=>{"),
            ("a.ts", "let a = ", "-"),
            ("a.ts", "let a = ", "a ? a : "),
            ("a.ts", "let a = ", "class{a="),
            ("a.ts", "", "{"),
            ("a.ts", "", "if(a)"),
            ("a.ts", "", "a:"),
            ("a.ts", "", "function a(){"),
            ("a.ts", "", "namespace a{"),
            ("a.ts", "", "class A{a(){"),
            ("a.ts", "", "switch(a){case a:"),
            ("a.tsx", "let a = ", "<a>"),
            ("a.tsx", "let a = ", "<a b={"),
            ("a.py", "", "["),
            ("a.py", "a = ", "("),
            ("a.py", "a = ", "{a:"),
            ("a.py", "a = ", "a("),
            ("a.py", "a = ", "a[a:"),
            ("a.py", "a = ", "-"),
            ("a.py", "a = ", "not "),
            ("a.py", "a = ", "a**"),
            ("a.py", "a = ", "lambda:"),
            ("a.py", "a = ", "a if a else "),
            ("a.py", "a = ", "[a for a in "),
            ("a.py", "for ", "[*"),
            ("a.py", "match a:\n  case ", "a("),
            ("a.py", "def a[A: ", "("),
        ];
        // On the smallest stack that a question has: the longest text that is read there without a look at it, and one that
        // can need more.
        for length in [ROOM / ROOM_FOR_EACH, 2 * ROOM / ROOM_FOR_EACH] {
            let read = || {
                for (path, front, form) in forms {
                    let text = front.to_owned() + &form.repeat((length - front.len()) / form.len());
                    let (path, text) = (ProjectPath::new(path).unwrap(), SourceText::new(text));
                    let outline = Outline::read(&path, &text).unwrap();
                    assert!(outline.all().len() < 500, "{form}");
                    assert!(!outline.open().is_empty(), "{form}");
                }
            };
            thread::scope(|scope| {
                let thread = thread::Builder::new().stack_size(ROOM);
                let thread = thread.spawn_scoped(scope, read).unwrap();
                thread.join().unwrap();
            });
        }
    }
}
