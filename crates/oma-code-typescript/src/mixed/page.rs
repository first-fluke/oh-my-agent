//! A file of MDX, Astro or Svelte as modules that TypeScript can read. So the compiler says where a name stands in
//! code, and where there is only a comment or a text.
//!
//! Every sign keeps its place, and what is no code is blank. What stands in braces is a statement of its own:
//! `{cart.total}` stays as it is, and `<Cart sum={total} {...rest}>` becomes `;Cart   ;(total);[...rest] `.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use oma_code_core::{ProjectPath, SourceText};

use super::attributes::{Attribute, attributes, can_run, name_of};
use super::module::{Canvas, GENERIC_TAIL, Modules, TAIL};
use super::tags::{Tags, Taker};
use super::{Reach, braces, outside, pieces, tag};
use crate::statements::{Reader, Token};

/// `names` are those that the question is about, by their places.
pub fn page<'n>(
    path: &ProjectPath,
    source: &SourceText,
    names: &'n BTreeMap<usize, &'n str>,
    reach: Reach,
) -> Option<Modules<'n>> {
    let kind = path.extension()?;
    let is_svelte = kind == "svelte";
    let text = source.as_str();
    let mut page = Page {
        text,
        names,
        reach,
        tags: Tags::new(path, text, reach),
        is_svelte,
        is_markdown: kind == "mdx",
        is_typed: false,
        has_nested_script: false,
        checks_script: true,
        depth: 0,
        scripts: Vec::new(),
        canvas: Canvas::new(source),
        script: Canvas::new(source),
        generic: Canvas::new(source),
        comments: Canvas::new(source),
        texts: BTreeSet::new(),
        runs: Vec::new(),
    };
    for part in pieces(path, text) {
        let piece = &text[part.clone()];
        if piece.starts_with('{') {
            page.expression(part, Around::Text);
        } else if piece.starts_with('<') {
            page.tag(part);
        } else {
            // The statements of MDX, and what Astro has between two lines with `---`.
            let begin = part.start + piece.len() - piece.trim_start_matches('-').len();
            let end = part.start + piece.strip_suffix("\n---").unwrap_or(piece).len();
            page.canvas.put(begin, &text[begin..end.max(begin)]);
            // An Astro frontmatter fence has to come first. MDX statements must be complete blocks.
            let before = text[..part.start].trim();
            if page.is_markdown {
                let esm = page.scripts.is_empty() && before.is_empty()
                    || page
                        .scripts
                        .last()
                        .is_some_and(|last| text[last.end..part.start].trim().is_empty());
                if esm && !piece.trim().contains('\n') {
                    page.scripts.push(begin..end.max(begin));
                }
            } else if before.is_empty() {
                page.scripts.push(begin..end.max(begin));
            }
        }
    }
    if !page.checks_script {
        page.scripts.clear();
    }
    let mut modules = Modules::new(names, &page.texts, page.scripts, page.runs);
    let ending = match (is_svelte, page.is_typed) {
        (false, _) => "tsx",
        // The braces of Svelte have no tags in them.
        (true, true) => "ts",
        (true, false) => "js",
    };
    modules.add(path, ".oma", ending, &page.canvas, TAIL)?;
    modules.add(path, ".comments.oma", "ts", &page.comments, TAIL)?;
    match is_svelte {
        true => {
            modules.add(path, ".generic.oma", "ts", &page.generic, GENERIC_TAIL)?;
            if page.has_nested_script {
                modules.add(path, ".script.oma", "js", &page.script, TAIL)?;
            }
        }
        // In Astro a script in the page sees nothing of what stands around it.
        false => modules.add(path, ".script.oma", "ts", &page.script, TAIL)?,
    }
    Some(modules)
}

struct Page<'t> {
    text: &'t str,
    names: &'t BTreeMap<usize, &'t str>,
    reach: Reach,
    tags: Tags<'t>,
    is_svelte: bool,
    is_markdown: bool,
    /// Its scripts say that they are TypeScript.
    is_typed: bool,
    has_nested_script: bool,
    checks_script: bool,
    /// So many elements and blocks of Svelte are around a place.
    depth: usize,
    /// See [`Modules::scripts`].
    scripts: Vec<Range<usize>>,
    canvas: Canvas<'t>,
    script: Canvas<'t>,
    /// The parameters of a type in `<script generics="T extends Cart">`.
    generic: Canvas<'t>,
    /// The comments that stand alone in braces. The tools of a language read types in them, as in
    /// `{/** @typedef {import("./cart").Cart} Props */}`. For the compiler a comment belongs to the statement behind
    /// it, and here all of them stand in front of the same one.
    comments: Canvas<'t>,
    /// The places at which there is only text for people, or a comment.
    texts: BTreeSet<usize>,
    /// See [`Modules::runs`].
    runs: Vec<Range<usize>>,
}

/// These have no end.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// What stands around braces.
enum Around {
    Text,
    /// They are the value of an attribute.
    Equals,
    /// They stand in a tag by themselves.
    Tag,
}

impl Page<'_> {
    fn is_text(&mut self, part: Range<usize>) {
        let places = self.names.range(part).map(|(at, _)| *at);
        self.texts.extend(places);
    }

    fn expression(&mut self, part: Range<usize>, around: Around) {
        let is_closed = part.len() > 1 && self.text[..part.end].ends_with('}');
        let end = part.end - usize::from(is_closed);
        let begin = part.start + 1;
        let word = match self.is_svelte {
            true => word_of_svelte(&self.text[begin..end]),
            false => "",
        };
        self.depth += usize::from(word.starts_with('#'));
        let is_end = word.starts_with('/');
        self.depth = self.depth.saturating_sub(usize::from(is_end));
        let code = begin + word.len()..end;
        self.is_text(begin..code.start);
        let mut inside = Reader {
            text: &self.text[..end],
            at: code.start,
        };
        let first = inside.token();
        if first == Token::End {
            // There is no code in it: `{/* total */}`.
            match self.text[code.clone()].contains("/**") {
                true => self.comments.put(code.start, &self.text[code]),
                false => self.is_text(code),
            }
            return;
        }
        if !word.is_empty() {
            self.block(word, code);
            return;
        }
        // A statement cannot begin with an object or a function without a name.
        let is_statement = !matches!(first, Token::Sign('{') | Token::Word("function" | "class"));
        let brackets = match around {
            Around::Text if is_statement => ["{", "}"],
            Around::Tag => ["[", "]"],
            _ => ["(", ")"],
        };
        self.canvas.take(code, brackets);
    }

    /// What stands behind a word of Svelte: `{#each carts as cart, i (cart.id)}` becomes
    /// `{0, carts ,  cart, i (cart.id)}`. That is a block because the next one can follow at once, and then there is no
    /// room for a `;`.
    fn block(&mut self, word: &str, code: Range<usize>) {
        let brackets = match word {
            "@const" => ["{const", "}"],
            // Its parameters are those of a function.
            "#snippet" => ["{function", "}"],
            _ if word.len() < 3 => ["(", ")"],
            _ => ["{0,", "}"],
        };
        if word == "@html" {
            self.runs.push(code.clone());
        }
        self.canvas.take(code.clone(), brackets);
        if let Some(word) = behind(word, &self.text[code.clone()]) {
            let comma = format!("{:1$}", ",", word.len());
            self.canvas.put(code.start + word.start, &comma);
        }
    }

    fn tag(&mut self, part: Range<usize>) {
        let text = self.text;
        let own = name_of(text, part.start);
        let tag_name = &text[own.clone()];
        let is_open = !text[part.clone()].starts_with("</");
        let has_text = is_open && ["script", "style"].contains(&tag_name);
        let is_svelte = self.is_svelte;
        if !is_open {
            self.depth = self.depth.saturating_sub(1);
        } else if !has_text && !text[part.clone()].ends_with("/>") && !VOID.contains(&tag_name) {
            self.depth += 1;
        }
        let head = match has_text {
            true => part.start..tag(text, part.start, is_svelte),
            false => part.clone(),
        };
        let taker = self.tags.taker(head.clone());
        if self.names.range(own.clone()).next().is_some() {
            if !self.tags.is_element(tag_name) {
                self.canvas.put(own.start - 1, ";");
                self.canvas.put(own.start, tag_name);
            } else if !self.reach.elements {
                self.is_text(own);
            }
        }
        let mut seen = BTreeSet::new();
        for attribute in attributes(text, head.clone(), is_svelte) {
            let settled = self.tags.settled(taker, &attribute, self.names);
            let Attribute { name, value } = attribute;
            let called = &text[name.clone()];
            if is_svelte && self.checks_script {
                // Svelte rejects a duplicate attribute or a comment in place of a shorthand before checking the script.
                let key = called.strip_prefix("bind:").unwrap_or(called);
                self.checks_script = !called.starts_with("{/*") && seen.insert(key);
            }
            if called.starts_with('{') {
                // `{...{ onclick: "total()" }}`
                self.runs.push(name.clone());
                // `{total}` is short for `total={total}`.
                self.expression(name, Around::Tag);
                continue;
            }
            self.texts.extend(settled);
            let code = self.tags.code(called, value.is_some());
            let has_code = code.is_some();
            // `bind:total` of a component is a prop of it, too.
            if let Some(code) = code
                && !(called.starts_with("bind:") && taker == Taker::Somebody)
            {
                let code = name.start + code.start..name.start + code.end;
                self.canvas.put(code.start - 1, ";");
                self.canvas.put(code.start, &text[code]);
            }
            let Some(value) = value else { continue };
            self.is_typed |= tag_name == "script"
                && self.depth == 0
                && called == "lang"
                && ["ts", "typescript"].contains(&&text[value.clone()]);
            let word = called.split_once(':').map(|(word, _)| word);
            let is_used = word.is_some_and(|word| WORDS.contains(&word));
            if !is_used && can_run(called, &text[value.clone()]) {
                self.runs.push(value.clone());
            }
            if is_svelte && has_text && called == "generics" {
                // A type parameter can hide a declaration from the module script.
                self.checks_script = false;
                self.generic.take_generic(value);
            } else if text[..value.start].ends_with(['"', '\'']) {
                let runs = self.reach.everyone && can_run(called, &text[value.clone()]);
                // `use:sort="total"` is for the function `sort`.
                let has_type = taker == Taker::Somebody || has_code || called == "slot";
                self.quoted(value, has_type, runs);
            } else if text[value.clone()].starts_with('{') {
                self.expression(value, Around::Equals);
            } else if text[value.clone()].starts_with('`') {
                self.canvas.take(value, ["(", ")"]);
            }
        }
        if has_text && tag_name == "script" {
            let end = part.end
                - if text[..part.end].ends_with("</script") {
                    8
                } else {
                    0
                };
            if head.end < end {
                if self.is_markdown {
                    // <script>{`total()`}</script>
                    self.runs.push(head.end..end);
                }
                // Only the browser runs one inside of something, and it sees nothing of the component.
                let canvas = if is_svelte && self.depth == 0 {
                    self.scripts.push(head.end..end);
                    &mut self.canvas
                } else {
                    self.has_nested_script = true;
                    &mut self.script
                };
                canvas.take(head.end..end, [";", ";"]);
            }
        }
    }

    /// The value of an attribute in quotation marks. Only in Svelte it can have code in it. `has_type`: somebody can
    /// have said what the attribute takes, and `column="total"` is a use where that is a `keyof Cart`. `runs`: it can
    /// be code.
    fn quoted(&mut self, value: Range<usize>, has_type: bool, runs: bool) {
        let is_name = self.names.get(&value.start) == Some(&&self.text[value.clone()]);
        let is_open = runs || has_type && is_name;
        let mut at = value.start;
        while self.is_svelte
            && let Some(next) = self.text[at..value.end].find('{')
        {
            let begin = at + next;
            if !is_open {
                self.is_text(at..begin);
            }
            at = braces(self.text, begin).min(value.end);
            self.expression(begin..at, Around::Text);
        }
        if !is_open {
            self.is_text(at..value.end);
        }
    }
}

/// Svelte and Astro use the value behind these themselves, as in `on:click={…}` and `class:list={…}`. No browser runs
/// what it is.
const WORDS: [&str; 14] = [
    "animate",
    "bind",
    "class",
    "client",
    "define",
    "in",
    "is",
    "let",
    "on",
    "out",
    "server",
    "style",
    "transition",
    "use",
];

/// Behind what in a block with this word Svelte declares something: `as` in `{#each carts as cart}`, `then` in
/// `{#await cart then it}`.
pub fn behind(word: &str, inside: &str) -> Option<Range<usize>> {
    let words: &[&str] = match word {
        "#each" => &["as"],
        "#await" => &["then", "catch"],
        _ => &[],
    };
    // It is the last one in `{#each carts as Cart[] as cart}`.
    outside(inside, words).last()
}

/// The word of Svelte that says what follows: `#if`, `:else if`, `@html`, `/each`. In `{/a/.test(b)}` there is none.
pub fn word_of_svelte(inside: &str) -> &str {
    let is_comment = inside.starts_with("//") || inside.starts_with("/*");
    if is_comment || !inside.starts_with(['#', ':', '@', '/']) {
        return "";
    }
    let end = |text: &str| text.find(char::is_whitespace).unwrap_or(text.len());
    let word = end(inside);
    if !inside[1..word]
        .chars()
        .all(|sign| sign.is_ascii_alphabetic())
    {
        return "";
    }
    let rest = inside[word..].trim_start();
    match &inside[..word] == ":else" && &rest[..end(rest)] == "if" {
        true => &inside[..inside.len() - rest.len() + "if".len()],
        false => &inside[..word],
    }
}

/// Code generated after the scripts. Only copied expressions have a position in the page.
#[derive(Default)]
pub struct Render {
    pub code: String,
    units: u32,
    pieces: Vec<(Range<u32>, u32)>,
}

impl Render {
    fn put(&mut self, code: &str) {
        self.code.push_str(code);
        self.units += u32::try_from(code.encode_utf16().count()).unwrap_or(u32::MAX);
    }

    fn copy(&mut self, source: &SourceText, part: Range<usize>) {
        let original = source.to_utf16(part.start)..source.to_utf16(part.end);
        self.pieces.push((original, self.units));
        self.put(&source.as_str()[part]);
    }

    pub fn mapped(&self, name: &Range<u32>) -> Option<Range<u32>> {
        self.pieces.iter().find_map(|(source, at)| {
            (source.start <= name.start && name.end <= source.end)
                .then(|| at + (name.start - source.start)..at + (name.end - source.start))
        })
    }

    fn condition(&mut self, source: &SourceText, test: Range<usize>) {
        self.put("\nif (");
        self.copy(source, test);
        self.put(") {");
    }

    fn each(&mut self, source: &SourceText, list: Range<usize>, mut binding: Range<usize>) {
        let value = source.as_str()[binding.clone()].trim();
        if value.starts_with('(') && value.ends_with(')') {
            let at = source.as_str()[binding.clone()].find('(').unwrap_or(0);
            binding = binding.start + at + 1..binding.start + at + value.len() - 1;
        }
        // The source of `row in row` is in the outer scope.
        let key = format!("__oma_list{}", self.pieces.len());
        self.put(&format!("\nconst {key} = __oma_rows("));
        self.copy(source, list);
        self.put(");\nfor (const [");
        self.copy(source, binding);
        self.put(&format!("] of {key}) {{"));
    }

    fn expression(&mut self, source: &SourceText, value: Range<usize>) {
        self.put("\nvoid (");
        self.copy(source, value);
        self.put("\n);");
    }
}

/// Reproduce the lexical scopes of template variables. Leave unfamiliar blocks to the framework.
pub fn render(
    path: &ProjectPath,
    source: &SourceText,
    offset: u32,
    script: &crate::tree::Tree,
) -> Option<Render> {
    let text = source.as_str();
    let vue = path.extension()? == "vue";
    let svelte = path.extension()? == "svelte";
    if text.contains("__oma_") || vue && !super::has_setup(path, text) {
        return None;
    }
    let mut out = Render {
        units: offset,
        ..Render::default()
    };
    let mut tags = Vec::new();
    let mut blocks: Vec<(&str, Option<String>)> = Vec::new();
    let mut opaque = 0;
    let parts = pieces(path, text);
    if vue || svelte {
        out.put("\ndeclare function __oma_rows<T>(xs: readonly T[]): [T, number][];");
        // Vue iterates over the values of a record, passing each value, its key and its index.
        if vue {
            out.put("\ndeclare function __oma_rows<T extends object>(xs: T): [T[keyof T], keyof T, number][];");
        }
    }
    if vue {
        // The default scoped slot receives the argument of the component's own $slots.default signature.
        out.put("\ndeclare function __oma_slot<T>(component: new (...args: any[]) => { $slots: { default(props: T): unknown } }): T;");
    }
    if svelte {
        out.put(
            "\ndeclare function __oma_store<T>(s: { subscribe(f: (v: T) => void): unknown }): T;",
        );
    }
    // The template reads the inner value of a setup ref. A plain object with a value field is not a ref.
    let mut refs = Vec::new();
    if vue {
        use crate::pinned::{Kind, Part};
        let root = script.root();
        let helpers = ["ref", "computed", "shallowRef"];
        let mut functions = BTreeSet::new();
        for node in root
            .below()
            .filter(|node| node.kind() == Kind::IMPORT_SPECIFIER)
        {
            let name = node.child(Part::Name);
            if crate::role::import_path(name).as_deref() == Some("vue")
                && helpers.contains(&&*name.text())
            {
                functions.insert(name.text());
            }
        }
        if !root
            .below()
            .any(|one| super::gives_name(one) && one.child(Part::Name).text() == "defineModel")
        {
            functions.insert("defineModel".into());
        }
        for node in root
            .below()
            .filter(|node| node.kind() == Kind::VARIABLE_DECLARATION)
        {
            let init = node.child(Part::Initializer);
            if init.kind() != Kind::CALL_EXPRESSION
                || !functions.contains(&init.child(Part::Expression).text())
            {
                continue;
            }
            if node.parent().parent().parent() != root {
                continue;
            }
            let name = node.child(Part::Name);
            if !name.is_word() {
                return None;
            }
            let name = name.text().into_owned();
            out.put(&format!("\nconst __oma_bound_{name} = {name};"));
            refs.push(name);
        }
    }
    out.put("\nasync function __oma_render() {");
    for name in refs {
        out.put(&format!("\nconst {name} = __oma_bound_{name}.value;"));
    }
    if svelte {
        let mut stores = BTreeSet::new();
        for part in &parts {
            let piece = &text[part.clone()];
            if !piece.starts_with('{') && !(piece.starts_with('<') && !piece.starts_with("<script"))
            {
                continue;
            }
            let mut read = Reader { text: piece, at: 0 };
            loop {
                match read.token() {
                    Token::End => break,
                    Token::Word(name)
                        if name.starts_with('$') && !name.starts_with("$$") && name.len() > 1 =>
                    {
                        stores.insert(&name[1..]);
                    }
                    _ => {}
                }
            }
        }
        for store in stores {
            out.put(&format!("\nconst ${store} = __oma_store({store});"));
        }
    }
    for part in parts {
        let piece = &text[part.clone()];
        if piece.starts_with('<') {
            let tag = &text[name_of(text, part.start)];
            if ["script", "style"].contains(&tag) {
                continue;
            }
            if !vue && !svelte {
                // A braced JSX attribute has an expression between the braces, at the page's own offset.
                for value in attributes(text, part.clone(), false).filter_map(|one| one.value) {
                    if text[value.clone()].starts_with('{')
                        && text[value.clone()].ends_with('}')
                        && braces(text, value.start) == value.end
                    {
                        out.expression(source, value.start + 1..value.end - 1);
                    }
                }
                continue;
            }
            if piece.starts_with("</") {
                let (name, scopes, slot) = tags.pop()?;
                if name != tag {
                    return None;
                }
                if slot {
                    opaque -= 1;
                }
                for _ in 0..scopes {
                    out.put("\n}");
                }
                continue;
            }
            let mut scopes = 0;
            let mut binding = None;
            let slot = opaque != 0
                || vue && tags.is_empty() && tag != "template"
                || attributes(text, part.clone(), svelte).any(|attr| {
                    let called = &text[attr.name];
                    if vue && matches!(called, "v-slot" | "v-slot:default" | "#default") {
                        let owner = if tag == "template" {
                            tags.last().map_or("", |(owner, _, _)| *owner)
                        } else {
                            tag
                        };
                        let valid = owner.starts_with(|c: char| c.is_ascii_uppercase())
                            && owner.chars().all(crate::statements::in_name);
                        if valid
                            && binding.is_none()
                            && let Some(value) = attr.value
                        {
                            binding = Some((owner, value));
                            return false;
                        }
                    }
                    called.starts_with('#')
                        || called.starts_with("v-slot")
                        || called.starts_with("let:")
                        || matches!(called, "v-pre" | "slot-scope" | "v-else" | "v-else-if")
                });
            let mut values = Vec::new();
            let mut condition = None;
            for attr in attributes(text, part.clone(), svelte) {
                let called = &text[attr.name];
                if slot {
                    continue;
                }
                let Some(value) = attr.value else { continue };
                if vue && called == "v-for" {
                    let split = outside(&text[value.clone()], &["in", "of"]).next()?;
                    out.each(
                        source,
                        value.start + split.end..value.end,
                        value.start..value.start + split.start,
                    );
                    scopes += 1;
                } else if vue && called == "v-if" {
                    condition = Some(value);
                } else if vue && (called.starts_with(':') || called.starts_with("v-bind:")) {
                    values.push(value);
                } else if svelte {
                    // In a quoted attribute the words surrounding the expressions are text for people.
                    let mut at = value.start;
                    while let Some(next) = text[at..value.end].find('{') {
                        let start = at + next;
                        let end = braces(text, start);
                        if end > value.end || end <= start + 1 || !text[start..end].ends_with('}') {
                            return None;
                        }
                        values.push(start + 1..end - 1);
                        at = end;
                    }
                }
            }
            if let Some(test) = condition {
                if scopes != 0 {
                    return None;
                }
                out.condition(source, test);
                scopes += 1;
            }
            if !slot && opaque == 0 {
                for value in values {
                    out.expression(source, value);
                }
                // The slot binds only the children, after the component's own attributes have been read.
                if let Some((owner, value)) = binding {
                    out.put("\n{ const ");
                    out.copy(source, value);
                    out.put(&format!(" = __oma_slot({owner});"));
                    scopes += 1;
                }
            }
            if piece.ends_with("/>") || VOID.contains(&tag) {
                for _ in 0..scopes {
                    out.put("\n}");
                }
            } else {
                if slot {
                    opaque += 1;
                }
                tags.push((tag, scopes, slot));
            }
            continue;
        }
        if !piece.starts_with('{') || opaque != 0 || vue && tags.is_empty() || !piece.ends_with('}')
        {
            continue;
        }
        let depth = if vue { 2 } else { 1 };
        if piece.len() < 2 * depth || vue && !piece.ends_with("}}") {
            return None;
        }
        let inner = part.start + depth..part.end - depth;
        let content = &text[inner.clone()];
        if content.trim_start().starts_with("/*") {
            continue;
        }
        let word = if svelte { word_of_svelte(content) } else { "" };
        let value = inner.start + word.len()..inner.end;
        match word {
            "" => out.expression(source, inner),
            "#each" => {
                let split = behind(word, &text[value.clone()])?;
                let start = value.start + split.end;
                let binding = &text[start..value.end];
                // In a keyed each block, the key sees the row just introduced by the loop.
                let key = binding.find('(').map(|at| start + at);
                out.each(
                    source,
                    value.start..value.start + split.start,
                    start..key.unwrap_or(value.end),
                );
                if let Some(key) = key {
                    if !binding.trim_end().ends_with(')') {
                        return None;
                    }
                    out.expression(source, key..value.end);
                }
                blocks.push(("/each", None));
            }
            "#await" => {
                let split = behind(word, &text[value.clone()]);
                let then = split
                    .as_ref()
                    .map_or(value.end, |split| value.start + split.start);
                let key = format!("__oma_promise{}", out.pieces.len());
                out.put(&format!("\nconst {key} = await ("));
                out.copy(source, value.start..then);
                out.put(");\n{");
                if let Some(split) = split {
                    if &text[then..value.start + split.end] != "then" {
                        return None;
                    }
                    out.put(" const ");
                    out.copy(source, value.start + split.end..value.end);
                    out.put(&format!(" = {key};"));
                    blocks.push(("/await", None));
                } else {
                    blocks.push(("/await", Some(key)));
                }
            }
            ":then" if blocks.last()?.0 == "/await" => {
                let key = blocks.last_mut()?.1.take()?;
                out.put("\n} { const ");
                out.copy(source, value);
                out.put(&format!(" = {key};"));
            }
            ":catch" if blocks.last()?.0 == "/await" => {
                out.put("\n} {");
                if !text[value.clone()].trim().is_empty() {
                    out.put(" const ");
                    out.copy(source, value);
                    out.put(" = null! as unknown;");
                }
            }
            "#if" => {
                out.condition(source, value);
                blocks.push(("/if", None));
            }
            ":else" if blocks.last()?.0 == "/if" => out.put("\n} else {"),
            ":else" if blocks.last()?.0 == "/each" => out.put("\n} {"),
            ":else if" if blocks.last()?.0 == "/if" => {
                out.put("\n} else ");
                out.condition(source, value);
            }
            // A snippet has its own parameters. A constant belongs to the surrounding block.
            "#snippet" => {
                out.put("\nfunction ");
                out.copy(source, value);
                out.put(" {");
                blocks.push(("/snippet", None));
            }
            "@const" => {
                out.put("\nconst ");
                out.copy(source, value);
                out.put(";");
            }
            "@render" => out.expression(source, value),
            "/if" | "/each" | "/await" | "/snippet" if blocks.pop()?.0 == word => out.put("\n}"),
            _ => return None,
        }
    }
    if !blocks.is_empty() || !tags.is_empty() {
        return None;
    }
    out.put("\n}\n");
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mixed::places;

    /// Only those who import the symbol know it.
    const REACH: Reach = Reach {
        elements: false,
        by_value: true,
        everyone: false,
    };

    /// The modules of a file without their blanks, then the places that are in none of them and can be code.
    fn read(path: &str, name: &str, text: &str) -> Vec<String> {
        read_for(REACH, path, name, text)
    }

    fn read_for(reach: Reach, path: &str, name: &str, text: &str) -> Vec<String> {
        let path = ProjectPath::new(path).unwrap();
        let source = SourceText::new(text);
        let names = places(&path, text, &BTreeSet::from([name]));
        let page = page(&path, &source, &names, reach).unwrap();
        let mut shown = Vec::new();
        for module in page.modules {
            let is_generic = module.path.as_str().contains(".generic");
            let tail = if is_generic { GENERIC_TAIL } else { TAIL };
            let code = module.text.strip_suffix(tail).unwrap();
            let units: Vec<_> = text.encode_utf16().collect();
            assert_eq!(code.encode_utf16().count(), units.len());
            for (at, unit) in code.encode_utf16().enumerate() {
                let sign = char::from_u32(unit.into()).unwrap_or(' ');
                let is_put =
                    " ;,()[]{}0function".contains(sign) || is_generic && "type_<".contains(sign);
                assert!(is_put || units[at] == unit, "{at} in {code}");
            }
            let code: Vec<_> = code.split_whitespace().collect();
            if !code.is_empty() {
                shown.push(code.join(" "));
            }
        }
        let left = page.left.iter().map(|at| {
            let line = &text[*at..];
            line.lines().next().unwrap_or_default().to_owned()
        });
        shown.extend(left);
        shown
    }

    #[test]
    fn markdown() {
        let text = "---\ntitle: total\n---\nimport { total } from './cart'\n\n# The total\n\n\
            The total is {total}, or `{total}`. {/* total */}\n\n\
            <Cart total={total} title=\"total\" {...total} {/* total */} /> <total total=\"1\" />\n\n\
            <cart.Total></cart.Total> 🚀{{ total: 1 }}\n";
        let wanted = [
            "import { total } from './cart' ;{total} ;(total) ;[...total] ;({ total: 1 })",
            "total={total} title=\"total\" {...total} {/* total */} /> <total total=\"1\" />",
            "total\" {...total} {/* total */} /> <total total=\"1\" />",
        ];
        assert_eq!(read("cart.mdx", "total", text), wanted);
        let text = "{/** @type {total} */} {/* total */} <b {/**total*/}/>";
        let wanted = ["/** @type {total} */ /**total*/"];
        assert_eq!(read("cart.mdx", "total", text), wanted);
        let text = "<Cart sum={1}>Cart</Cart> <cart.Cart />";
        let wanted = [";Cart ;(1) ;Cart ;cart.Cart"];
        assert_eq!(read("cart.mdx", "Cart", text), wanted);
    }

    /// The names in these texts stay open when somebody has said what an attribute takes, or when a browser can run
    /// them.
    #[test]
    fn texts_that_can_be_a_name() {
        let everyone = Reach {
            elements: true,
            by_value: true,
            everyone: true,
        };
        for (tag, open, run) in [
            ("<b total=\"1\" a=\"total\" b='a total c' />", 0, 3),
            ("<b slot=\"total\" slot=\"a total c\" />", 1, 2),
            ("<slot total=\"1\" a=\"total\" b=\"a total c\" />", 0, 2),
            ("<a-b total=\"1\" a=\"total\" b=\"a total c\" />", 2, 3),
            ("<b is=\"c\" total a=\"total\" b=\"a total c\" />", 2, 3),
            ("<Cart total=\"1\" a=\"total\" b=\"a total c\" />", 2, 3),
            ("<total></total>", 0, 2),
            ("<b title=\"a total c\" class='total' />", 0, 1),
            ("<Cart title=\"a total c\" class='total' />", 1, 1),
            ("<a href=\"javascript:total()\">b</a>", 0, 1),
        ] {
            for path in ["cart.mdx", "cart.astro", "cart.svelte"] {
                assert_eq!(read(path, "total", tag).len(), open, "{tag}");
                let run_by_all = read_for(everyone, path, "total", tag);
                assert_eq!(run_by_all.len(), run, "{tag}");
            }
        }
    }

    #[test]
    fn astro() {
        let text = "---\nconst total = 1;\n---\n<p title={total} total>{list.map(() => <b>{total}</b>)}</p>\n\
            <p set:html={total} title=`${total}` />\n\
            <style define:vars={{ total }}>.total { color: red }</style>\n\
            <script>const total = 2;</script>";
        let wanted = [
            "const total = 1; ;(total) ;{list.map(() => <b>{total}</b>)} ;(total) ;(`${total}`) ;({ total })",
            ";const total = 2;;",
        ];
        assert_eq!(read("cart.astro", "total", text), wanted);
    }

    #[test]
    fn svelte() {
        for (text, wanted) in [
            (
                "<script lang=\"ts\">let total = $total;</script>{total}",
                ";let total = $total;; ;{total}",
            ),
            (
                "{#if total}total{:else if total > 1}total{/if}",
                ";{0, total} ;{0, total > 1}",
            ),
            (
                "{#each total as one, i (one.total)}{/each}",
                ";{0, total , one, i (one.total)}",
            ),
            (
                "{#await total then one}{:catch total}{/await}",
                ";{0, total , one} ;{0, total}",
            ),
            (
                "{@html total}{@render total()}",
                ";{0, total} ;{0, total()}",
            ),
            (
                "{#key total}{total}{/key}{/* total */}{@ total}",
                ";{0, total}{total} ;( total)",
            ),
            (
                "{#each total as Cart[] as { total = 1, ...one } (one.total)}{/each}",
                ";{0, total as Cart[] , { total = 1, ...one } (one.total)}",
            ),
            (
                "{#snippet total(one: total, two = 1)}{one.total}{/snippet}",
                "{function total(one: total, two = 1)}{one.total}",
            ),
            (
                "{@const one: total = 1}{one.total}",
                ";{const one: total = 1}{one.total}",
            ),
            (
                "<b title=\"the total of {total}\" {total} />",
                ";{total} ;[total]",
            ),
            ("<input bind:value={total} total={1} />", ";(total) ;(1)"),
            ("{/total/.test(total)}", "{/total/.test(total)}"),
            (
                "<script lang=\"ts\" generics=\"T extends total\"></script>",
                "type _<T extends total",
            ),
            (
                "<b title=\"{a[\"total\"]} total\" total=\"1\" />",
                ";{a[\"total\"]}",
            ),
        ] {
            assert_eq!(read("cart.svelte", "total", text), [wanted], "{text}");
        }
        let text = "{#key render}{@render render()}{/key}";
        let wanted = [";{0, render} ;{0, render()}"];
        assert_eq!(read("cart.svelte", "render", text), wanted);
        // These are code without a value of their own.
        for tag in ["<b use:total />", "<b class:total />", "<b bind:total />"] {
            assert_eq!(read("cart.svelte", "total", tag), [";total"], "{tag}");
        }
        // And this is what the component has, too.
        let tag = "<Cart bind:total />";
        assert_eq!(read("cart.svelte", "total", tag), ["total />"], "{tag}");
    }
}
