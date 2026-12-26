//! What only MDX has: statements between paragraphs, and code to look at.

use super::attributes::until;
use super::{braces, tag};
use crate::statements::{Reader, Token, in_name};

/// Where the piece ends that begins here, and whether it is code. Nothing when it is one that others have, too.
pub fn piece(text: &str, at: usize) -> Option<(usize, bool)> {
    let rest = &text[at..];
    let line = &text[..at];
    let line = &line[line.rfind('\n').map_or(0, |end| end + 1)..];
    if line.is_empty() && is_statement(rest) {
        return Some((statements(text, at), true));
    }
    let sign = rest.chars().next()?;
    if sign == '\\' {
        // `\{` is no brace.
        let next = rest[1..].chars().next();
        return Some((at + 1 + next.map_or(0, char::len_utf8), false));
    }
    if !['`', '~'].contains(&sign) {
        return None;
    }
    let count = rest.len() - rest.trim_start_matches(sign).len();
    let info = rest[count..].lines().next().unwrap_or_default();
    // A list or a quotation can stand around it.
    let inside = line.trim_start_matches(|sign| " \t>-*+.)0123456789".contains(sign));
    let end = if count >= 3 && inside.is_empty() && (sign == '~' || !info.contains(sign)) {
        let item = item(&text[..at - line.len()], line);
        fence(rest, sign, count, line.matches('>').count(), item)
    } else if sign == '`' {
        // Without a second one it is only a sign.
        span(inside, rest, count).unwrap_or(count)
    } else {
        count
    };
    Some((at + end, false))
}

fn is_statement(rest: &str) -> bool {
    let mut words = ["import", "export"].iter();
    words.any(|word| {
        let behind = rest.strip_prefix(word);
        behind.is_some_and(|behind| !behind.starts_with(in_name))
    })
}

/// Where the statements end that begin here: with an empty line, unless they go on behind it.
fn statements(text: &str, begin: usize) -> usize {
    let mut read = Reader { text, at: begin };
    let (mut depth, mut is_whole) = (0, false);
    loop {
        let behind = read.at;
        read.skip();
        if is_whole
            && depth == 0
            && let Some(end) = empty_line(&text[behind..read.at])
        {
            return behind + end;
        }
        is_whole = match read.token() {
            Token::Word(word) => !["default", "from"].contains(&word),
            Token::Text(_) => true,
            Token::Sign(sign) => {
                match sign {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                // What an arrow gives back can stand behind an empty line.
                ")]};>/".contains(sign) && !text[..read.at].ends_with("=>")
            }
            Token::End => return text.len(),
        };
    }
}

/// The end of the first empty line in what stands between two tokens.
fn empty_line(space: &str) -> Option<usize> {
    let mut at = 0;
    while at < space.len() {
        let rest = &space[at..];
        let blank = rest.find('/').unwrap_or(rest.len());
        let mut ends = rest[..blank].match_indices('\n');
        if let Some((end, _)) = ends.nth(1) {
            return Some(at + end + 1);
        }
        let comment = &rest[blank..];
        at += blank
            + match comment.starts_with("//") {
                true => comment.find('\n').unwrap_or(comment.len()),
                false => comment.find("*/").map_or(comment.len(), |end| end + 2),
            };
    }
    None
}

/// The end of a block of code between two lines with marks. Without a second one it is the end of what stands around
/// it: of so many quotations, of the item of a list whose text begins at the column `item`, or of the text.
fn fence(rest: &str, sign: char, count: usize, quotations: usize, item: usize) -> usize {
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        let mut inside = line.trim_start();
        let mut depth = 0;
        while at > 0
            && depth < quotations
            && let Some(quoted) = inside.strip_prefix('>')
        {
            depth += 1;
            inside = quoted.trim_start();
        }
        let is_out = depth < quotations || !inside.is_empty() && column(line, inside) < item;
        if at > 0 && is_out {
            return at;
        }
        let behind = inside.trim_start_matches(sign);
        let is_end = inside.len() - behind.len() >= count && behind.trim().is_empty();
        if at > 0 && is_end {
            return at + line.trim_end().len();
        }
        at += line.len();
    }
    rest.len()
}

/// The column at which the text of the item of a list begins in which a line stands, or the first one when it stands in
/// none. `begin`: what stands in this line in front of its own text.
fn item(before: &str, begin: &str) -> usize {
    let own = begin.rsplit('>').next().unwrap_or_default();
    let indent = column(own, "");
    if !own.trim().is_empty() || indent == 0 {
        return indent;
    }
    // Another line begins the item, and all between them stand as far to the right as its text.
    let mut lines = before.lines().rev().map(|line| (line, line.trim_start()));
    let first = lines.find(|(line, inside)| !inside.is_empty() && column(line, inside) < indent);
    let text = first.and_then(|(line, inside)| {
        let number = inside.trim_start_matches(|sign: char| sign.is_ascii_digit());
        let mark = inside.strip_prefix(['-', '*', '+']);
        let text = mark.or_else(|| number.strip_prefix(['.', ')']))?;
        text.starts_with([' ', '\t'])
            .then(|| column(line, text.trim_start()))
    });
    text.filter(|text| *text <= indent).unwrap_or(0)
}

/// At which column of a line does this end of it begin?
fn column(line: &str, end: &str) -> usize {
    let begin = &line[..line.len() - end.len()];
    let begin = begin.rsplit('>').next().unwrap_or_default();
    begin.chars().fold(0, |column, sign| match sign {
        '\t' => column / 4 * 4 + 4,
        _ => column + 1,
    })
}

/// The end of code in a line of text: behind the next marks that are as many, in the same paragraph. `begin`: what
/// stands in this line in front of it.
fn span(begin: &str, rest: &str, count: usize) -> Option<usize> {
    let line = rest.find('\n').map_or(rest.len(), |end| end + 1);
    let mut end = line;
    if begin.starts_with('|') {
        // Each cell of a table stands for itself.
        let is_end = |(at, _): &(usize, &str)| !rest[..*at].ends_with('\\');
        end = rest[..line]
            .match_indices('|')
            .find(is_end)
            .map_or(line, |(at, _)| at);
    } else if !begin.starts_with('#') {
        while !begins_block(&rest[end..]) {
            end += rest[end..]
                .find('\n')
                .map_or(rest.len() - end, |end| end + 1);
        }
    }
    let mut at = count;
    while let Some(next) = rest[at..end].find('`') {
        let marks = &rest[at + next..end];
        let marks = marks.len() - marks.trim_start_matches('`').len();
        at += next + marks;
        if marks == count {
            return Some(at);
        }
    }
    None
}

/// Does the line that begins here end the paragraph in front of it?
fn begins_block(rest: &str) -> bool {
    let line = rest.lines().next().unwrap_or_default().trim_start();
    let number = line.trim_start_matches(|sign: char| sign.is_ascii_digit());
    let is_numbered = number.len() < line.len() && number.starts_with(['.', ')']);
    let mut marks = ["#", ">", "|", "- ", "* ", "+ ", "```", "~~~"].iter();
    // `===` makes a title of the line in front of it, and `***` is a line between two paragraphs.
    let mut rules = ['=', '-', '*', '_'].iter();
    let is_rule = rules.any(|rule| line.trim_end().chars().all(|sign| sign == *rule));
    is_rule || is_numbered || marks.any(|mark| line.starts_with(mark)) || is_code(rest)
}

/// Are there only tags and code in braces in the line that begins here, so that MDX takes it for no part of a text?
/// Each of them can go on in the next line.
fn is_code(rest: &str) -> bool {
    let mut at = 0;
    loop {
        at = until(rest, at, |sign| !sign.is_whitespace() || sign == '\n');
        let mut signs = rest[at..].chars();
        at = match (signs.next(), signs.next()) {
            (None | Some('\n'), _) => return true,
            (Some('{'), _) => braces(rest, at),
            (Some('<'), Some(next)) if next.is_alphabetic() || "/>".contains(next) => {
                tag(rest, at, false)
            }
            _ => return false,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_statements_end() {
        for (statement, rest) in [
            ("import a from 'a'\n\n", "The text."),
            ("export const a = 1 // one\n  \n", "The text."),
            ("export const a = {\n\n  b: 1\n\n};\r\n\r\n", "The text."),
            ("export const a = `\n\n`\n\n", "{a}"),
            ("export const a =\n\n  1\n\n", "The text."),
            ("export default\n\nfunction a() {}\n\n", "The text."),
            ("export const a = () =>\n\n  1\n\n", "The text."),
            (
                "export const a = 1 /* one\n\n two */\n/* three */\n\n",
                "The text.",
            ),
            ("import a from 'a'\nexport { a }\n\n", "The text."),
            ("import a from 'a'", ""),
        ] {
            let text = format!("{statement}{rest}");
            assert_eq!(piece(&text, 0), Some((statement.len(), true)), "{text}");
        }
        for text in ["exportToCanvas({", "important", "exports.total"] {
            assert_eq!(piece(text, 0), None, "{text}");
        }
    }

    #[test]
    fn where_code_to_look_at_ends() {
        for (code, rest) in [
            ("`a`", " {b}"),
            ("``a ` b``", " {c}"),
            ("`a\nb`", " {c}"),
            // These stand alone.
            ("`", "a {b}\n\nc` d"),
            ("`", "a {b}\n- c` d"),
            // Between them stands a line that is no text.
            ("`", "a\n<b c={d} />\ne`"),
            ("`", "a\n  <b\n  c={d}\n/> {/* e */}\t\r\nf`"),
            ("`", "a\n{b}\nc`"),
            ("`a\n<b>c</b>\nd`", " {e}"),
            ("`a\n{b} c\nd`", " {e}"),
            ("`a\nb < c\nd`", " {e}"),
            ("`", "a\n===\nb`"),
            ("`", "a\n| b` | c |"),
            ("``", "a {b}` c"),
            ("```ts\na\n```", "\n{b}"),
            ("```ts\na\n````", "\n{b}"),
            ("````\n```\na\n```\n````", "\n{b}"),
            ("```\na ```\n```", "\n{b}"),
            ("~~~\n```\n~~~", "\n{b}"),
            ("```\n> ```\n```", "\n{b}"),
            ("```a``` b```", ""),
            ("\\{", "a}"),
            ("~~", "a~~ {b}"),
        ] {
            let text = format!("{code}{rest}");
            let end = if code == "```a``` b```" {
                7
            } else {
                code.len()
            };
            assert_eq!(piece(&text, 0), Some((end, false)), "{text}");
        }
    }

    /// A list, a quotation, a title or a table ends the code in it. `«` stands where it begins, and `»` where it ends.
    #[test]
    fn where_code_in_another_block_ends() {
        for marked in [
            // The marks have to be the first ones in their line.
            "a «```b```» {c}\n```",
            "> - «```\n>   a\n>   ```»\n{b}",
            "> «```\n> a\n>\n»\n{b}",
            "> «```\n> > a\n> ```»\n{b}",
            "> > «```\n> > a\n»> b\n",
            "- «```\n  a\n\n»{b}",
            "- «```\n  a\n  ```»\n{b}",
            "- a\n\n  «```\n\n  b\n  ```»\n{c}",
            "- a\n\n  «```\n  b\n\n»{c}\n```\nd\n```",
            "-\t«```\n\ta\n\t```»\n{b}",
            "10. a\n    - «```\n      b\n»    c",
            // These stand in no item.
            "1. a\n\n  «```\nb\n  ```»\n{c}",
            "**a**\n\n  «```\nb\n  ```»\n{c}",
            "<A>\n  «```\nb\n  ```»\n</A>",
            "# a «`» b\n{c} `",
            "| a «`» | b |\n| {c} | ` |",
            "| «`a \\| b`» | {c} |",
        ] {
            let text = marked.replace(['«', '»'], "");
            let [begin, end] = ['«', '»'].map(|mark| marked.find(mark).unwrap());
            let end = end - '«'.len_utf8();
            assert_eq!(piece(&text, begin), Some((end, false)), "{text}");
        }
    }
}
