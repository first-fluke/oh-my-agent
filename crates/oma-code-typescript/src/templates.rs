//! Templates of Angular, and templates that are texts in a file: which places in them are code?
//!
//! Only the compiler of the framework knows what a name in them means, so each place with the name is named
//! as open. But much of a template is text for people, and a word there is no name. Where a look at the text
//! does not tell, it counts as code.

use std::collections::BTreeMap;
use std::ops::Range;

use oma_code_core::{Context, Language, Open, Position, ProjectPath, Why, Word};

use crate::statements::{Reader, Token, in_name};

/// What an agent can do about a place in a template.
const TEMPLATE: &str =
    "only the compiler of the framework understands a template, so look at this place";

/// What an agent can do about a template whose file nobody knows.
const UNKNOWN: &str = "nobody knows which file this template is, so find it out and look at it";

/// A template that a file has.
#[derive(Debug, PartialEq, Eq)]
enum Template {
    /// Its text, and whether it stands in backticks.
    Here(Range<usize>, bool),
    /// The value of a `host` object: code, all of it.
    Code(Range<usize>),
    /// The path of the file that has it.
    File(String),
    /// Where it is named, and its file is not a text.
    Unknown(usize),
}

/// The places of a member in the templates of these files, and in the files that they name. `components`: the
/// files that declare a component, a directive, or an input or output of one. The name of an attribute counts
/// only when one of them has the name.
pub fn open(
    context: &Context,
    files: &[ProjectPath],
    components: &[ProjectPath],
    name: &str,
) -> Vec<Open> {
    if files.is_empty() {
        return Vec::new();
    }
    let word = Word::new(name, Language::TypeScript);
    let has_component = components.iter().any(|file| {
        context
            .read(file)
            .is_ok_and(|text| word.is_in(text.as_str()))
    });
    let has_angular = !components.is_empty();
    // Two components can name one template.
    let mut found: BTreeMap<(ProjectPath, Position), &'static str> = BTreeMap::new();
    for file in files {
        let Ok(source) = context.read(file) else {
            continue;
        };
        let text = source.as_str();
        let is_angular = text.contains("@Component(") || text.contains("@Directive(");
        for template in templates(text, is_angular) {
            match template {
                Template::Here(range, is_backtick) => {
                    let part = &text[range.clone()];
                    let shape = shape(part, is_angular, is_backtick);
                    for at in places(part, name, &shape, has_component) {
                        let at = source.position(range.start + at);
                        found.insert((file.clone(), at), TEMPLATE);
                    }
                }
                Template::Code(range) => {
                    let shape = Shape {
                        code: vec![range],
                        attributes: Vec::new(),
                    };
                    for at in places(text, name, &shape, has_component) {
                        found.insert((file.clone(), source.position(at)), TEMPLATE);
                    }
                }
                Template::File(path) => {
                    let Ok(path) = file.folder().join(&path) else {
                        continue;
                    };
                    let Ok(source) = context.read(&path) else {
                        continue;
                    };
                    let shape = shape(source.as_str(), true, false);
                    for at in places(source.as_str(), name, &shape, has_component) {
                        found.insert((path.clone(), source.position(at)), TEMPLATE);
                    }
                }
                Template::Unknown(at) if has_angular || is_angular => {
                    found.insert((file.clone(), source.position(at)), UNKNOWN);
                }
                Template::Unknown(_) => {}
            }
        }
    }
    let open = found
        .into_iter()
        .map(|((path, at), message)| Open::at(path, at, Why::Undecided, message));
    open.collect()
}

struct Tok<'t> {
    token: Token<'t>,
    start: usize,
    end: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Brace {
    Object { expect_key: bool, ternary: u32 },
    Class,
    Type,
    Block { in_case: bool, ternary: u32 },
}

#[derive(Clone, Copy)]
enum Scope {
    Brace(Brace),
    Paren {
        is_params: bool,
        in_default: bool,
        ternary: u32,
    },
    Bracket {
        is_pattern: bool,
        ternary: u32,
    },
}

/// The templates of a file: the text behind `template:`, the file behind `templateUrl:`, and the values of
/// `host: { … }`, which only a component or a directive has. Comments, strings, destructuring patterns and
/// TypeScript types stay out.
fn templates(text: &str, is_angular: bool) -> Vec<Template> {
    let tokens = tokenize(text);
    let has_keyword = tokens.iter().any(|tok| {
        matches!(
            tok.token,
            Token::Word("template" | "templateUrl" | "host")
                | Token::Text("template" | "templateUrl" | "host")
        )
    });
    if !has_keyword {
        return Vec::new();
    }
    let close = matching(&tokens);
    let last_gt = tokens.iter().rposition(|tok| tok.token == Token::Sign('>'));

    let mut found = Vec::new();
    let mut scopes: Vec<Scope> = Vec::new();
    let mut top_ternary = 0_u32;
    let mut type_brace_depth = 0_u32;
    let mut in_type: Option<usize> = None;
    let mut type_angle = 0_u32;
    let mut type_expect_atom = false;
    let mut pending_brace: Option<(usize, Brace)> = None;
    let mut in_var_stmt: Option<usize> = None;
    let mut in_var_binding = false;
    let mut prev = Token::End;
    let mut prev2 = Token::End;
    let mut was_ternary_colon = false;

    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i].token;
        let next = tokens.get(i + 1).map(|t| t.token);

        // Leave a type annotation or type alias when the type expression ends at its own depth.
        if in_type == Some(scopes.len()) && type_angle == 0 {
            let exits = match tok {
                Token::Sign(';' | ',' | ')' | ']' | '}') => true,
                Token::Sign('=') if next == Some(Token::Sign('>')) && prev == Token::Sign(')') => {
                    type_expect_atom = true;
                    prev2 = tok;
                    prev = Token::Sign('>');
                    was_ternary_colon = false;
                    i += 2;
                    continue;
                }
                Token::Sign('=') => true,
                Token::Sign('(') if !type_expect_atom && prev == Token::Sign('>') => false,
                _ if !type_expect_atom => !is_type_continuation(tok),
                _ => false,
            };
            if exits {
                in_type = None;
            }
        }

        if in_type.is_some() || type_brace_depth > 0 {
            match tok {
                Token::Sign('=') if next == Some(Token::Sign('>')) => {
                    type_expect_atom = true;
                    prev2 = tok;
                    prev = Token::Sign('>');
                    was_ternary_colon = false;
                    i += 2;
                    continue;
                }
                Token::Sign('<') => {
                    if in_type == Some(scopes.len()) {
                        type_angle += 1;
                    }
                    type_expect_atom = true;
                }
                Token::Sign('>') => {
                    if in_type == Some(scopes.len()) {
                        type_angle = type_angle.saturating_sub(1);
                    }
                    type_expect_atom = false;
                }
                Token::Sign('{') => {
                    type_brace_depth += 1;
                    scopes.push(Scope::Brace(Brace::Type));
                    type_expect_atom = true;
                }
                Token::Sign('}') => {
                    if let Some(Scope::Brace(kind)) = scopes.last().copied() {
                        scopes.pop();
                        if kind == Brace::Type {
                            type_brace_depth = type_brace_depth.saturating_sub(1);
                        }
                    }
                    type_expect_atom = false;
                }
                Token::Sign('(') => {
                    scopes.push(Scope::Paren {
                        is_params: false,
                        in_default: false,
                        ternary: 0,
                    });
                    type_expect_atom = true;
                }
                Token::Sign(')') => {
                    if matches!(scopes.last(), Some(Scope::Paren { .. })) {
                        scopes.pop();
                    }
                    type_expect_atom = false;
                }
                Token::Sign('[') => {
                    scopes.push(Scope::Bracket {
                        is_pattern: false,
                        ternary: 0,
                    });
                    type_expect_atom = true;
                }
                Token::Sign(']') => {
                    if matches!(scopes.last(), Some(Scope::Bracket { .. })) {
                        scopes.pop();
                    }
                    type_expect_atom = false;
                }
                _ => {
                    type_expect_atom = is_type_prefix(tok);
                }
            }
            prev2 = prev;
            prev = tok;
            was_ternary_colon = false;
            i += 1;
            continue;
        }

        let in_object_key = matches!(
            scopes.last(),
            Some(Scope::Brace(Brace::Object {
                expect_key: true,
                ..
            }))
        );
        let is_key_colon = in_object_key && next == Some(Token::Sign(':'));
        let is_member = prev == Token::Sign('.');

        // Object literal properties: `template:`, `templateUrl:`, `host: { … }`.
        if is_key_colon && let Token::Word(key) | Token::Text(key) = tok {
            match key {
                "template" => {
                    if let Some(val) = tokens.get(i + 2)
                        && matches!(val.token, Token::Text(_))
                    {
                        let is_backtick = text.as_bytes()[val.start] == b'`';
                        found.push(Template::Here(val.start + 1..val.end - 1, is_backtick));
                    }
                }
                "templateUrl" => match tokens.get(i + 2) {
                    Some(
                        val @ Tok {
                            token: Token::Text(path),
                            ..
                        },
                    ) if !(text.as_bytes()[val.start] == b'`' && path.contains("${"))
                        && matches!(
                            tokens.get(i + 3).map(|t| t.token),
                            None | Some(Token::Sign(',' | '}') | Token::Word("as" | "satisfies"))
                        ) =>
                    {
                        found.push(Template::File((*path).to_owned()));
                    }
                    _ => found.push(Template::Unknown(tokens[i].start)),
                },
                "host"
                    if is_angular
                        && tokens.get(i + 2).map(|t| t.token) == Some(Token::Sign('{')) =>
                {
                    let end = close[i + 2];
                    found.extend(host_values(&tokens, i + 2, end));
                    if let Some(Scope::Brace(Brace::Object { expect_key, .. })) = scopes.last_mut()
                    {
                        *expect_key = false;
                    }
                    if end == usize::MAX {
                        break;
                    }
                    prev2 = Token::Sign('{');
                    prev = Token::Sign('}');
                    was_ternary_colon = false;
                    i = end + 1;
                    continue;
                }
                _ => {}
            }
        } else if !is_member
            && tok == Token::Word("template")
            && is_single_eq(&tokens, i + 1)
            && let Some(val) = tokens.get(i + 2)
            && matches!(val.token, Token::Text(_))
        {
            // Class field or variable initialized with a template string: `template = `<i></i>``.
            let is_backtick = text.as_bytes()[val.start] == b'`';
            found.push(Template::Here(val.start + 1..val.end - 1, is_backtick));
        }

        if in_object_key
            && !is_key_colon
            && !matches!(tok, Token::Sign(',' | '}'))
            && let Some(Scope::Brace(Brace::Object { expect_key, .. })) = scopes.last_mut()
        {
            *expect_key = false;
        }

        // `type Name [<...>] = <Type>` alias declaration.
        if !is_member
            && !is_key_colon
            && tok == Token::Word("type")
            && let Some(after_eq) = type_alias_start(&tokens, &close, i, last_gt)
        {
            in_type = Some(scopes.len());
            type_expect_atom = true;
            prev2 = tokens[after_eq - 2].token;
            prev = Token::Sign('=');
            was_ternary_colon = false;
            i = after_eq;
            continue;
        }

        // Generic type arguments in expressions: `new Map<string, { templateUrl: string }>()`.
        if tok == Token::Sign('<')
            && can_precede_type_args(prev)
            && let Some(end) = type_args_end(&tokens, &close, text, i, last_gt)
        {
            prev2 = prev;
            prev = Token::Sign('>');
            was_ternary_colon = false;
            i = end + 1;
            continue;
        }

        if in_var_stmt == Some(scopes.len()) && !is_member && !is_key_colon && is_stmt_start(tok) {
            in_var_stmt = None;
            in_var_binding = false;
        }

        let mut next_ternary_colon = false;
        match tok {
            Token::Word("interface") if !is_member && !is_key_colon => {
                pending_brace = Some((scopes.len(), Brace::Type));
            }
            Token::Word("class") if !is_member && !is_key_colon => {
                pending_brace = Some((scopes.len(), Brace::Class));
            }
            Token::Word("as" | "satisfies") if !is_member && !is_key_colon => {
                in_type = Some(scopes.len());
                type_expect_atom = true;
            }
            Token::Word("const" | "let" | "var") if !is_member && !is_key_colon => {
                in_var_stmt = Some(scopes.len());
                in_var_binding = true;
            }
            Token::Word("case") if !is_member && !is_key_colon => {
                if let Some(Scope::Brace(Brace::Block { in_case, .. })) = scopes.last_mut() {
                    *in_case = true;
                }
            }
            Token::Sign('(') => {
                let ternary = current_ternary(&scopes, top_ternary);
                let is_params = is_param_paren(&tokens, &close, i, prev, ternary);
                scopes.push(Scope::Paren {
                    is_params,
                    in_default: false,
                    ternary: 0,
                });
            }
            Token::Sign(')') => {
                if matches!(scopes.last(), Some(Scope::Paren { .. })) {
                    scopes.pop();
                }
            }
            Token::Sign('[') => {
                let end = close[i];
                let after = (end != usize::MAX)
                    .then(|| tokens.get(end + 1).map(|t| t.token))
                    .flatten();
                let is_pattern = in_var_binding
                    || matches!(
                        scopes.last(),
                        Some(Scope::Paren {
                            is_params: true,
                            in_default: false,
                            ..
                        }) | Some(Scope::Bracket {
                            is_pattern: true,
                            ..
                        })
                    )
                    || (end != usize::MAX
                        && (is_single_eq(&tokens, end + 1)
                            || matches!(after, Some(Token::Word("of" | "in")))));
                scopes.push(Scope::Bracket {
                    is_pattern,
                    ternary: 0,
                });
            }
            Token::Sign(']') => {
                if matches!(scopes.last(), Some(Scope::Bracket { .. })) {
                    scopes.pop();
                }
            }
            Token::Sign('{') => {
                let kind = if let Some((depth, kind)) = pending_brace
                    && depth == scopes.len()
                {
                    pending_brace = None;
                    kind
                } else {
                    let ternary = current_ternary(&scopes, top_ternary);
                    let in_pattern = in_var_binding
                        || matches!(
                            scopes.last(),
                            Some(Scope::Paren {
                                is_params: true,
                                in_default: false,
                                ..
                            }) | Some(Scope::Bracket {
                                is_pattern: true,
                                ..
                            })
                        );
                    let end = close[i];
                    let after_destructuring = end != usize::MAX
                        && (is_single_eq(&tokens, end + 1)
                            || (ternary == 0
                                && tokens.get(end + 1).map(|t| t.token) == Some(Token::Sign(':')))
                            || matches!(
                                tokens.get(end + 1).map(|t| t.token),
                                Some(Token::Word("of" | "in"))
                            ));
                    let is_object = !in_pattern
                        && !after_destructuring
                        && is_object_prefix(prev, prev2, scopes.last(), was_ternary_colon);
                    if is_object {
                        Brace::Object {
                            expect_key: true,
                            ternary: 0,
                        }
                    } else {
                        Brace::Block {
                            in_case: false,
                            ternary: 0,
                        }
                    }
                };
                if kind == Brace::Type {
                    type_brace_depth += 1;
                }
                scopes.push(Scope::Brace(kind));
            }
            Token::Sign('}') => {
                if matches!(scopes.last(), Some(Scope::Brace(_))) {
                    scopes.pop();
                }
            }
            Token::Sign('?') => {
                let in_param_head = matches!(
                    scopes.last(),
                    Some(Scope::Paren {
                        is_params: true,
                        in_default: false,
                        ..
                    })
                );
                if !in_param_head
                    && prev != Token::Sign('?')
                    && !matches!(next, Some(Token::Sign('.' | '?' | ':')))
                    && let Some(ternary) = current_ternary_mut(&mut scopes, &mut top_ternary)
                {
                    *ternary += 1;
                }
            }
            Token::Sign(':') => {
                if let Some(Scope::Brace(Brace::Object {
                    expect_key: expect_key @ true,
                    ..
                })) = scopes.last_mut()
                {
                    *expect_key = false;
                } else if let Some(ternary) = current_ternary_mut(&mut scopes, &mut top_ternary)
                    && *ternary > 0
                {
                    *ternary -= 1;
                    next_ternary_colon = true;
                } else if let Some(Scope::Brace(Brace::Block {
                    in_case: in_case @ true,
                    ..
                })) = scopes.last_mut()
                {
                    *in_case = false;
                } else if prev != Token::Word("default")
                    && (in_var_binding
                        || prev == Token::Sign(')')
                        || matches!(
                            scopes.last(),
                            Some(Scope::Paren {
                                is_params: true,
                                in_default: false,
                                ..
                            }) | Some(Scope::Brace(Brace::Class))
                        ))
                {
                    in_type = Some(scopes.len());
                    type_expect_atom = true;
                }
            }
            Token::Sign(',') => match scopes.last_mut() {
                Some(Scope::Brace(Brace::Object {
                    expect_key,
                    ternary,
                })) => {
                    *expect_key = true;
                    *ternary = 0;
                }
                Some(Scope::Paren {
                    is_params: true,
                    in_default,
                    ternary,
                }) => {
                    *in_default = false;
                    *ternary = 0;
                }
                _ => {
                    if in_var_stmt == Some(scopes.len()) {
                        in_var_binding = true;
                    }
                }
            },
            Token::Sign(';') => {
                if in_var_stmt == Some(scopes.len()) {
                    in_var_stmt = None;
                    in_var_binding = false;
                }
                if let Some(ternary) = current_ternary_mut(&mut scopes, &mut top_ternary) {
                    *ternary = 0;
                }
                if pending_brace.is_some_and(|(depth, _)| depth == scopes.len()) {
                    pending_brace = None;
                }
            }
            Token::Sign('=') if is_single_eq(&tokens, i) => {
                if in_var_stmt == Some(scopes.len()) {
                    in_var_binding = false;
                }
                if let Some(Scope::Paren {
                    is_params: true,
                    in_default,
                    ..
                }) = scopes.last_mut()
                {
                    *in_default = true;
                }
            }
            _ => {}
        }

        prev2 = prev;
        prev = tok;
        was_ternary_colon = next_ternary_colon;
        i += 1;
    }
    found
}

fn tokenize(text: &str) -> Vec<Tok<'_>> {
    let mut tokens = Vec::new();
    let mut read = Reader { text, at: 0 };
    loop {
        read.skip();
        let start = read.at;
        let token = read.token();
        if token == Token::End {
            break;
        }
        tokens.push(Tok {
            token,
            start,
            end: read.at,
        });
    }
    tokens
}

/// The matching closing index for each `(`, `{` and `[`, or `usize::MAX` when unclosed.
fn matching(tokens: &[Tok<'_>]) -> Vec<usize> {
    let mut close = vec![usize::MAX; tokens.len()];
    let mut open: Vec<(usize, char)> = Vec::new();
    for (i, tok) in tokens.iter().enumerate() {
        match tok.token {
            Token::Sign(sign @ ('(' | '{' | '[')) => open.push((i, sign)),
            Token::Sign(end @ (')' | '}' | ']')) => {
                let want = match end {
                    ')' => '(',
                    '}' => '{',
                    _ => '[',
                };
                if let Some(pos) = open.iter().rposition(|(_, sign)| *sign == want) {
                    let (at, _) = open.remove(pos);
                    close[at] = i;
                    open.truncate(pos);
                }
            }
            _ => {}
        }
    }
    close
}

/// The values of `host: { … }` inside the brace at `open`: they are code.
fn host_values(tokens: &[Tok<'_>], open: usize, end: usize) -> Vec<Template> {
    let mut found = Vec::new();
    let limit = end.min(tokens.len());
    let mut depth = 1_u32;
    let mut i = open + 1;
    while i < limit && depth > 0 {
        match tokens[i].token {
            Token::Sign('{') => depth += 1,
            Token::Sign('}') => depth -= 1,
            Token::Sign(':') if depth == 1 => {
                if let Some(val) = tokens.get(i + 1)
                    && matches!(val.token, Token::Text(_))
                {
                    found.push(Template::Code(val.start + 1..val.end - 1));
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    found
}

fn is_single_eq(tokens: &[Tok<'_>], idx: usize) -> bool {
    let is_eq = tokens.get(idx).map(|t| t.token) == Some(Token::Sign('='));
    let after_ok = !matches!(
        tokens.get(idx + 1).map(|t| t.token),
        Some(Token::Sign('=' | '>'))
    );
    let before_ok = idx == 0
        || !matches!(
            tokens[idx - 1].token,
            Token::Sign(
                '=' | '!' | '<' | '>' | '+' | '-' | '*' | '/' | '%' | '&' | '|' | '^' | '?'
            )
        );
    is_eq && after_ok && before_ok
}

fn is_type_continuation(tok: Token<'_>) -> bool {
    matches!(
        tok,
        Token::Sign('|' | '&' | '?' | ':' | '[' | '.' | '<')
            | Token::Word("extends" | "is" | "asserts")
    )
}

fn is_type_prefix(tok: Token<'_>) -> bool {
    matches!(
        tok,
        Token::Sign('|' | '&' | '?' | ':' | '=' | '<' | ',' | '.')
            | Token::Word(
                "extends"
                    | "infer"
                    | "keyof"
                    | "typeof"
                    | "readonly"
                    | "unique"
                    | "is"
                    | "asserts"
                    | "new"
            )
    )
}

fn is_stmt_start(tok: Token<'_>) -> bool {
    matches!(
        tok,
        Token::Sign('@')
            | Token::Word(
                "export"
                    | "import"
                    | "function"
                    | "class"
                    | "interface"
                    | "return"
                    | "if"
                    | "for"
                    | "while"
                    | "switch"
                    | "try"
                    | "throw"
                    | "break"
                    | "continue"
                    | "do"
                    | "enum"
                    | "namespace"
            )
    )
}

fn current_ternary(scopes: &[Scope], top: u32) -> u32 {
    match scopes.last() {
        Some(
            Scope::Brace(Brace::Object { ternary, .. } | Brace::Block { ternary, .. })
            | Scope::Paren { ternary, .. }
            | Scope::Bracket { ternary, .. },
        ) => *ternary,
        Some(Scope::Brace(Brace::Class | Brace::Type)) => 0,
        None => top,
    }
}

fn current_ternary_mut<'a>(scopes: &'a mut [Scope], top: &'a mut u32) -> Option<&'a mut u32> {
    match scopes.last_mut() {
        Some(
            Scope::Brace(Brace::Object { ternary, .. } | Brace::Block { ternary, .. })
            | Scope::Paren { ternary, .. }
            | Scope::Bracket { ternary, .. },
        ) => Some(ternary),
        Some(Scope::Brace(Brace::Class | Brace::Type)) => None,
        None => Some(top),
    }
}

fn is_param_paren(
    tokens: &[Tok<'_>],
    close: &[usize],
    open: usize,
    prev: Token<'_>,
    ternary: u32,
) -> bool {
    let end = close[open];
    if end == usize::MAX
        || matches!(
            prev,
            Token::Word("if" | "while" | "for" | "switch" | "with")
        )
    {
        return false;
    }
    let after = tokens.get(end + 1).map(|t| t.token);
    let is_arrow = after == Some(Token::Sign('='))
        && tokens.get(end + 2).map(|t| t.token) == Some(Token::Sign('>'));
    let is_body = after == Some(Token::Sign('{'));
    let is_ret_type = after == Some(Token::Sign(':')) && ternary == 0;
    is_arrow || is_body || is_ret_type
}

fn is_object_prefix(
    prev: Token<'_>,
    prev2: Token<'_>,
    scope: Option<&Scope>,
    was_ternary_colon: bool,
) -> bool {
    match prev {
        Token::Sign(
            '(' | '[' | ',' | '?' | '!' | '&' | '|' | '+' | '-' | '*' | '/' | '%' | '^' | '~' | '=',
        ) => true,
        Token::Sign(':') => {
            was_ternary_colon || matches!(scope, Some(Scope::Brace(Brace::Object { .. })))
        }
        Token::Sign('.') => prev2 == Token::Sign('.'),
        Token::Word(
            "return" | "yield" | "await" | "throw" | "default" | "case" | "typeof" | "void"
            | "delete" | "in" | "instanceof" | "of",
        ) => true,
        _ => false,
    }
}

/// The token index right behind `=` in `type Name [<...>] = …`, if this starts a type alias.
fn type_alias_start(
    tokens: &[Tok<'_>],
    close: &[usize],
    at: usize,
    last_gt: Option<usize>,
) -> Option<usize> {
    if !matches!(tokens.get(at + 1).map(|t| t.token), Some(Token::Word(_))) {
        return None;
    }
    match tokens.get(at + 2).map(|t| t.token) {
        Some(Token::Sign('=')) => Some(at + 3),
        Some(Token::Sign('<')) => {
            let end = angle_end(tokens, close, at + 2, last_gt)?;
            (tokens.get(end + 1).map(|t| t.token) == Some(Token::Sign('='))).then_some(end + 2)
        }
        _ => None,
    }
}

fn can_precede_type_args(prev: Token<'_>) -> bool {
    match prev {
        Token::Sign(')' | ']' | '>') => true,
        Token::Word(word) => !matches!(
            word,
            "return"
                | "yield"
                | "await"
                | "throw"
                | "case"
                | "in"
                | "of"
                | "instanceof"
                | "typeof"
                | "void"
                | "delete"
                | "else"
        ),
        _ => false,
    }
}

/// The matching `>` of a generic type argument list `<…>` before `(`, `{`, a backtick or `extends`/`implements`.
fn type_args_end(
    tokens: &[Tok<'_>],
    close: &[usize],
    text: &str,
    open: usize,
    last_gt: Option<usize>,
) -> Option<usize> {
    let end = angle_end(tokens, close, open, last_gt)?;
    let after = tokens.get(end + 1)?;
    let is_generic = match after.token {
        Token::Sign('(' | '{') | Token::Word("extends" | "implements") => true,
        Token::Text(_) => text.as_bytes()[after.start] == b'`',
        _ => false,
    };
    is_generic.then_some(end)
}

/// The matching `>` of `<…>`, skipping balanced brackets and `=>`, stopping on `;`, `&&` or `||`.
fn angle_end(
    tokens: &[Tok<'_>],
    close: &[usize],
    open: usize,
    last_gt: Option<usize>,
) -> Option<usize> {
    let last = last_gt?;
    if last <= open {
        return None;
    }
    let mut angle = 1_u32;
    let mut j = open + 1;
    while j <= last {
        match tokens[j].token {
            Token::Sign('(' | '{' | '[') if close[j] != usize::MAX => j = close[j],
            Token::Sign('<') => angle += 1,
            Token::Sign('>') => {
                angle -= 1;
                if angle == 0 {
                    return Some(j);
                }
            }
            Token::Sign('=') if tokens.get(j + 1).map(|t| t.token) == Some(Token::Sign('>')) => {
                j += 1;
            }
            Token::Sign(';') => return None,
            Token::Sign('&') if tokens.get(j + 1).map(|t| t.token) == Some(Token::Sign('&')) => {
                return None;
            }
            Token::Sign('|') if tokens.get(j + 1).map(|t| t.token) == Some(Token::Sign('|')) => {
                return None;
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// What a template has for a name: the parts that are code, and the names of its attributes.
struct Shape {
    code: Vec<Range<usize>>,
    attributes: Vec<Range<usize>>,
}

/// Where a member is named in a template: in code, and as the name of an attribute when a component or a
/// directive of the project has the name.
fn places(text: &str, name: &str, shape: &Shape, has_component: bool) -> Vec<usize> {
    let mut found = Vec::new();
    for code in &shape.code {
        let mut read = Reader {
            text: &text[code.clone()],
            at: 0,
        };
        let mut prev = Token::End;
        loop {
            let token = read.token();
            match token {
                Token::Word(word) if word == name => found.push(code.start + read.at - name.len()),
                // Of all texts in code only `cart['total']` has a name.
                Token::Text(word)
                    if word == name
                        && prev == Token::Sign('[')
                        && read.clone().token() == Token::Sign(']') =>
                {
                    found.push(code.start + read.at - name.len() - 1);
                }
                Token::End => break,
                _ => {}
            }
            prev = token;
        }
    }
    if has_component {
        for attribute in &shape.attributes {
            let (at, word) = plain(&text[attribute.clone()]);
            if word == name {
                found.push(attribute.start + at);
            }
        }
    }
    found.sort_unstable();
    found
}

fn shape(text: &str, is_angular: bool, is_backtick: bool) -> Shape {
    let mut shape = Shape {
        code: Vec::new(),
        attributes: Vec::new(),
    };
    let last_close = text.rfind('>');
    let mut at = 0;
    while at < text.len() {
        at = piece(text, at, last_close, is_angular, is_backtick, &mut shape);
    }
    shape
}

/// Is this `$` at the end of `before` unescaped, so `${…}` begins an interpolation?
fn is_interpolation(before: &str) -> bool {
    before.strip_suffix('$').is_some_and(|before| {
        let slashes = before
            .bytes()
            .rev()
            .take_while(|byte| *byte == b'\\')
            .count();
        slashes % 2 == 0
    })
}

/// Where the piece ends that begins here. What is code in it goes to the shape.
fn piece(
    text: &str,
    at: usize,
    last_close: Option<usize>,
    is_angular: bool,
    is_backtick: bool,
    shape: &mut Shape,
) -> usize {
    let rest = &text[at..];
    let behind = |from: usize, end: &str| {
        rest[from..]
            .find(end)
            .map_or(text.len(), |found| at + from + found + end.len())
    };
    if rest.starts_with("<!--") {
        return behind(4, "-->");
    }
    // In a text with backticks `${…}` is code of the file, not of the template.
    if is_backtick && rest.starts_with('{') && is_interpolation(&text[..at]) {
        return closing(text, at, '{', '}');
    }
    if rest.starts_with("{{") {
        let end = closing(text, at, '{', '}');
        shape.code.push(at..end);
        return end;
    }
    if rest.starts_with('<') && last_close.is_some_and(|last| last >= at) {
        let next = &rest[1..];
        if next.starts_with(|sign: char| sign.is_alphabetic()) {
            return tag(text, at, is_angular, shape);
        }
        // The end of a tag, or something like `<!doctype html>`.
        if next.starts_with(['/', '!']) {
            return behind(0, ">");
        }
    }
    if rest.starts_with('@')
        && let Some((code, end)) = block(text, at)
    {
        shape.code.push(code);
        return end;
    }
    let next = rest
        .find(['<', '{', '@'])
        .map_or(text.len(), |found| at + found);
    match next > at {
        true => next,
        false => at + rest.chars().next().map_or(1, char::len_utf8),
    }
}

/// Where the tag ends that begins here. What is code in it goes to the shape: the value of a bound attribute,
/// and the braces in the value of any other.
fn tag(text: &str, at: usize, is_angular: bool, shape: &mut Shape) -> usize {
    let rest = &text[at + 1..];
    let name = rest
        .find(|sign: char| !(sign.is_alphanumeric() || sign == '-'))
        .unwrap_or(rest.len());
    let name = &rest[..name];
    let mut at = at + 1 + name.len();
    if let Some(end) = match name {
        "script" => Some("</script>"),
        "style" => Some("</style>"),
        _ => None,
    } {
        let open = text[at..]
            .find('>')
            .map_or(text.len(), |found| at + found + 1);
        let closed = text[open..]
            .find(end)
            .map_or(text.len(), |found| open + found + end.len());
        return closed;
    }
    loop {
        let rest = &text[at..];
        let trimmed = rest.trim_start();
        at += rest.len() - trimmed.len();
        let Some(first) = trimmed.chars().next() else {
            return text.len();
        };
        if first == '>' {
            return at + 1;
        }
        if trimmed.starts_with("/>") {
            return at + 2;
        }
        let is_name = |sign: char| sign.is_whitespace() || matches!(sign, '=' | '>' | '/');
        let length = trimmed.find(is_name).unwrap_or(trimmed.len());
        if length == 0 {
            // A sign that begins no attribute.
            at += first.len_utf8();
            continue;
        }
        let attribute = at..at + length;
        at += length;
        if is_angular {
            shape.attributes.push(attribute.clone());
        }
        let after = text[at..].trim_start();
        let eq = text.len() - after.len();
        if after.starts_with('=') {
            let (value, next) = value(text, eq + 1);
            at = next;
            if is_bound(&text[attribute], is_angular) {
                shape.code.push(value);
            } else {
                let mut from = value.start;
                while let Some(open) = text[from..value.end].find("{{") {
                    let begin = from + open;
                    let end = closing(text, begin, '{', '}').min(value.end);
                    shape.code.push(begin..end);
                    from = end;
                }
            }
        }
    }
}

/// The value of an attribute, without its quotation marks, and the place behind it.
fn value(text: &str, at: usize) -> (Range<usize>, usize) {
    let rest = text[at..].trim_start();
    let at = text.len() - rest.len();
    match rest.chars().next() {
        Some(mark @ ('"' | '\'')) => {
            let end = rest[1..].find(mark).map_or(rest.len(), |found| found + 1);
            (at + 1..at + end, at + (end + 1).min(rest.len()))
        }
        _ => {
            let end = rest
                .find(|sign: char| sign.is_whitespace() || sign == '>')
                .unwrap_or(rest.len());
            (at..at + end, at + end)
        }
    }
}

/// The code of a block, and where the block ends: `@if (cart.total)`, `@defer (when cart.total)` or
/// `@let a = cart.total;`. Nothing where `@` belongs to a name, like in an address.
fn block(text: &str, at: usize) -> Option<(Range<usize>, usize)> {
    if text[..at].ends_with(in_name) {
        return None;
    }
    let mut read = Reader { text, at: at + 1 };
    let Token::Word(mut name) = read.token() else {
        return None;
    };
    if name == "else" {
        let Token::Word("if") = read.token() else {
            return None;
        };
        name = "if";
    }
    if name == "let" {
        // `@let total = cart.total;` is code, also the name that it declares.
        let begin = read.at;
        return loop {
            match read.token() {
                Token::Sign(';') => break Some((begin..read.at - 1, read.at)),
                Token::End => break Some((begin..read.at, read.at)),
                _ => {}
            }
        };
    }
    if !["if", "for", "switch", "case", "defer"].contains(&name) {
        return None;
    }
    read.skip();
    if !text[read.at..].starts_with('(') {
        return None;
    }
    let end = closing(text, read.at, '(', ')');
    Some((read.at..end, end))
}

/// The end of what begins with this bracket: `(…)` and `{…}` can stand in each other, and a quotation mark
/// holds a text. The end of the text when there is no closing bracket.
fn closing(text: &str, at: usize, open: char, close: char) -> usize {
    let mut read = Reader { text, at };
    let mut depth = 0;
    loop {
        match read.token() {
            Token::Sign(sign) if sign == open => depth += 1,
            Token::Sign(sign) if sign == close && depth == 1 => return read.at,
            Token::Sign(sign) if sign == close => depth -= 1,
            Token::End => return text.len(),
            _ => {}
        }
    }
}

/// Is the value of this attribute code? In Angular it is bound by `[…]`, `(…)`, `[(…)]`, `*…`, `bind-…`,
/// `on-…` or `bindon-…`, in Vue by `:…`, `@…`, `#…`, `.…` or `v-…`.
fn is_bound(attribute: &str, is_angular: bool) -> bool {
    match is_angular {
        true => {
            attribute.starts_with(['[', '(', '*'])
                || ["bind-", "on-", "bindon-"]
                    .iter()
                    .any(|mark| attribute.starts_with(*mark))
        }
        false => attribute.starts_with([':', '@', '#', '.']) || attribute.starts_with("v-"),
    }
}

/// The name of an attribute without what binds it, and where it begins: `total` of `[total]`.
fn plain(attribute: &str) -> (usize, &str) {
    let marks = ["bindon-", "bind-", "on-", "[(", "[", "(", "*"];
    let mark = marks.iter().find(|mark| attribute.starts_with(**mark));
    let (at, name) = match mark {
        Some(mark) => (mark.len(), &attribute[mark.len()..]),
        None => (0, attribute),
    };
    let name = [")]", "]", ")"]
        .iter()
        .find_map(|end| name.strip_suffix(end))
        .unwrap_or(name);
    (at, name)
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    /// Compares the places of `total` with the marks `«` in front of them.
    #[track_caller]
    fn check(is_angular: bool, is_backtick: bool, has_component: bool, marked: &str) {
        let text = marked.replace('«', "");
        let mut found = text.clone();
        let shape = shape(&text, is_angular, is_backtick);
        for at in places(&text, "total", &shape, has_component).iter().rev() {
            found.insert(*at, '«');
        }
        assert_eq!(found, marked);
    }

    #[test]
    fn names_in_a_template_of_angular() {
        for marked in [
            "<b>{{ cart.«total }}</b> {{ «total }} {{ cart.«total | number }}",
            "<b [title]=\"cart.«total\" (click)=\"add(cart.«total)\" [(ngModel)]=\"cart.«total\"></b>",
            "<b [title] = \"cart.«total\" (click) = 'add(cart.«total)' title = \"a {{ cart.«total }}\"></b>",
            "<b *ngIf=\"cart.«total\" *ngFor=\"let one of cart.«total\" bind-title=\"cart.«total\"></b>",
            "<b [title]=\"cart['«total']\" [alt]=\"'total' + cart.«total\" [id]=\"'the total is here'\" [lang]=\"say('total')\"></b>",
            "<b [title]=\"cart[ '«total' ]\" [alt]='cart[  \"«total\"  ]'></b>",
            "@if (cart.«total) { <b></b> } @else if (cart.«total) { <i></i> } @else { total }",
            "@for (one of cart.«total; track one) { <b></b> } @switch (cart.«total) { @case (1) { a } }",
            "@defer (when cart.«total) { <b></b> } @defer (on viewport; prefetch when cart.«total) { <i></i> }",
            "@let a = cart.«total; @let b = 1; @let «total = 2;",
            "<b title=\"a {{ cart.«total }}\" title=\"the total\">the total</b> <!-- cart.total -->",
            "<p>Größe: {{ cart.«total }}</p> 1 < 2 total@if (x) me@for (y)",
            "<script>const total = cart.total;</script><style>.total { color: red }</style>",
        ] {
            check(true, false, false, marked);
        }
        // The name of an attribute counts only when a component or a directive has the name.
        for marked in [
            "<app-row [«total]=\"1\" («total)=\"add(1)\" [(«total)]=\"one\" «total=\"1\"></app-row>",
            "<app-row bind-«total=\"1\" on-«total=\"add(1)\" bindon-«total=\"one\" *«total></app-row>",
        ] {
            check(true, false, true, marked);
            check(true, false, false, &marked.replace('«', ""));
        }
        let others = "<b title=\"total\" [attr.title]=\"one\" [class.total]=\"one\" [style.total.px]=\"one\" let-total #total></b>";
        check(true, false, true, others);
    }

    #[test]
    fn names_in_a_template_of_vue() {
        for marked in [
            "<b>{{ cart.«total }}</b> <b :title=\"cart.«total\" @click=\"add(cart.«total)\" v-if=\"cart.«total\" #default=\"{ «total }\" .prop=\"«total\" />",
            "<b title=\"a {{ cart.«total }}\" title=\"the total\">the total</b> <b total=\"1\"></b>",
        ] {
            check(false, false, true, marked);
        }
    }

    #[test]
    fn names_in_a_text_with_backticks() {
        let text = "<b>{{ cart.«total }}</b> ${cart.total} ${ok ? '<i>{{ cart.total }}</i>' : ''}";
        check(true, true, false, text);
        // Nested backticks inside `${…}` do not swallow the template expressions behind them.
        check(
            true,
            true,
            false,
            "${ok ? `<i>x</i>` : ''}<b>{{ cart.«total }}</b>",
        );
        // Without backticks it is a text of the template like any other.
        check(
            true,
            false,
            false,
            &text.replace("{{ cart.total }}</i>", "{{ cart.«total }}</i>"),
        );
    }

    #[test]
    fn repeated_open_brackets_without_closing_are_linear() {
        let mut text = "<".repeat(50_000);
        text.push_str("{{ cart.total }}");
        let shape = shape(&text, true, false);
        assert_eq!(places(&text, "total", &shape, false), [50_008]);
    }

    #[test]
    fn the_templates_of_a_file() {
        let text = "@Component({ templateUrl: './page.html' })\n\
            @Component({ template: `<b></b>` })\n\
            @Component({ templateUrl: file })\n\
            @Directive({ host: { '(click)': 'add()' } })\n\
            export class Row { template = `<i></i>`; }";
        assert_eq!(
            templates(text, true),
            [
                Template::File("./page.html".to_owned()),
                Template::Here(67..74, true),
                Template::Unknown(92),
                Template::Code(146..151),
                Template::Here(189..196, true),
            ]
        );
        // Without a component or a directive in the file, `host` means something else.
        assert_eq!(templates(text, false).len(), 4);
        // The values of `host: { … }` are code, all of them.
        let value = "add(cart.total); cart['total']; 'the total'";
        let whole = 0..value.len();
        let shape = Shape {
            code: vec![whole],
            attributes: Vec::new(),
        };
        assert_eq!(places(value, "total", &shape, false), [9, 23]);
    }

    #[test]
    fn types_comments_and_destructuring_are_not_templates() {
        let noise = "\
            // templateUrl: x\n\
            /* templateUrl: y\n template: '<b>{{ cart.total }}</b>' */\n\
            const text = \"templateUrl: z\";\n\
            export interface Options { templateUrl: string; template?: '<b>{{ cart.total }}</b>'; }\n\
            export type Config = { templateUrl: string } & { template: string };\n\
            export type Generic<T = { templateUrl: string }> = { templateUrl: T };\n\
            const map: Map<string, { templateUrl: string }> = new Map<string, { templateUrl: string }>();\n\
            const typed: { templateUrl: string } = {} as { templateUrl: string };\n\
            const fn: (a: number) => { templateUrl: string } = (a) => ({ a } as any);\n\
            function load(templateUrl: string, opts?: { templateUrl: string }): { templateUrl: string } {\n\
                const { templateUrl: url } = opts ?? { templateUrl: './a.html' };\n\
                const pick = url ? templateUrl : '';\n\
                if (templateUrl === 'a') { return { templateUrl }; }\n\
                return { a: url ? templateUrl : '' } as any;\n\
            }\n\
            const destruct = ({ templateUrl: u }: Options) => u;\n\
            class Holder { templateUrl?: string; templateUrl2: { templateUrl: string }; }\n\
        ";
        assert_eq!(
            templates(noise, false),
            [Template::File("./a.html".to_owned())]
        );
        assert_eq!(
            templates(noise, true),
            [Template::File("./a.html".to_owned())]
        );
    }

    #[test]
    fn unknown_template_url_needs_angular_in_the_project() {
        let non_angular = "export const cfg = { templateUrl: getUrl() };";
        let project = Project::new(&[("src/cfg.ts", non_angular)]);
        let files = [ProjectPath::new("src/cfg.ts").unwrap()];
        assert!(open(&project.context(), &files, &[], "total").is_empty());
    }

    #[test]
    fn nested_backticks_in_inline_component() {
        let text = "@Component({ template: `${ok ? `<i>x</i>` : ''}<b>{{ cart.total }}</b>` })";
        let project = Project::new(&[("src/inline.ts", text)]);
        let files = [ProjectPath::new("src/inline.ts").unwrap()];
        let found = open(&project.context(), &files, &[], "total");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].at.unwrap().to_string(), "1:59");
    }

    #[test]
    fn inherited_input_in_a_base_class() {
        let base = "import { Input } from './kit';\nexport class Base { @Input() price = 1; }";
        let child = "@Component({ selector: 'app-child', template: '<app-child [price]=\"1\"></app-child>' })\nexport class Child extends Base {}";
        let project = Project::new(&[("src/base.ts", base), ("src/child.ts", child)]);
        let files = [ProjectPath::new("src/child.ts").unwrap()];
        let components = [
            ProjectPath::new("src/base.ts").unwrap(),
            ProjectPath::new("src/child.ts").unwrap(),
        ];
        let found = open(&project.context(), &files, &components, "price");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path.as_str(), "src/child.ts");
    }

    /// The places stand at the names, also behind letters that are not ASCII, and with `CRLF`.
    #[test]
    fn the_places_of_an_answer() {
        let page = "import { Component } from './kit';\n@Component({ templateUrl: './page.html' })\nexport class Page {}";
        let html = "<p>Größe: {{ cart.total }}</p>\r\n<b [title]=\"cart.total\"></b>\r\n";
        let inline = "@Component({ template: `<p>Größe: {{ cart.total }}</p>` })";
        let project = Project::new(&[
            ("src/page.ts", page),
            ("src/page.html", html),
            ("src/inline.ts", inline),
        ]);
        let files = ["src/page.ts", "src/inline.ts"].map(|file| ProjectPath::new(file).unwrap());
        let open = open(&project.context(), &files, &[], "total");
        let places: Vec<_> = open
            .iter()
            .map(|one| (one.path.as_str(), one.at.unwrap().to_string()))
            .collect();
        assert_eq!(
            places,
            [
                ("src/inline.ts", "1:43".to_owned()),
                ("src/page.html", "1:19".to_owned()),
                ("src/page.html", "2:18".to_owned()),
            ]
        );
    }
}
