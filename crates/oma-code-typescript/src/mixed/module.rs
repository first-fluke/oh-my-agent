//! A file like `cart.vue` as modules that TypeScript can read. So the compiler says which names the file declares
//! itself.
//!
//! Every sign keeps its place, and what is no code is blank. An expression in the template gets brackets in place of
//! what stands around it: `{{ cart.total }}` becomes ` ( cart.total ) `, and `<CartItem :sum="total">` becomes
//! `;CartItem      (total) `. What `v-for` and the pattern of a slot declare has no declaration there.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use oma_code_core::{ProjectPath, SourceText};

use super::attributes::{Attribute, attributes, bound, can_run, name_of, until};
use super::tags::{Tags, Taker};
use super::{MODEL, Reach, outside, pieces, tag};
use crate::statements::in_name;

pub struct Module {
    /// It lies beside the file, so its import paths mean the same.
    pub path: ProjectPath,
    pub text: String,
    /// The names of the question in it, counted in UTF-16.
    pub places: Vec<Range<u32>>,
}

/// All that TypeScript can read of a file.
pub struct Modules<'n> {
    names: &'n BTreeMap<usize, &'n str>,
    /// The first one has the scripts of the file.
    pub modules: Vec<Module>,
    /// Where these scripts stand. The other code of that module is in tags.
    pub scripts: Vec<Range<usize>>,
    /// Names of the question that are in none of them, although nothing says that they are only text for people.
    pub left: BTreeSet<usize>,
    /// Where the file has code that can make a text which a browser runs: ``onclick={`total(${id})`}``.
    pub runs: Vec<Range<usize>>,
}

impl<'n> Modules<'n> {
    /// `texts`: where there is only text for people, or a comment.
    pub fn new(
        names: &'n BTreeMap<usize, &'n str>,
        texts: &BTreeSet<usize>,
        scripts: Vec<Range<usize>>,
        runs: Vec<Range<usize>>,
    ) -> Self {
        let left = names.keys().filter(|at| !texts.contains(at));
        Self {
            names,
            modules: Vec::new(),
            scripts,
            left: left.copied().collect(),
            runs,
        }
    }

    pub fn add(
        &mut self,
        path: &ProjectPath,
        kind: &str,
        ending: &str,
        canvas: &Canvas,
        tail: &str,
    ) -> Option<()> {
        let names = self.names.iter();
        let found = names.filter_map(|(at, name)| Some((*at, canvas.place(*at, name)?)));
        let found: BTreeMap<_, _> = found.collect();
        self.left.retain(|at| !found.contains_key(at));
        self.modules.push(Module {
            path: ProjectPath::new(&format!("{path}{kind}.{ending}")).ok()?,
            text: canvas.text() + tail,
            places: found.into_values().collect(),
        });
        Some(())
    }
}

/// `names` are those that the question is about, by their places. A template can write them in another way,
/// `<cart-item>` for `CartItem`. Nothing when somebody has to know more than Vue to read the file.
pub fn vue<'n>(
    path: &ProjectPath,
    source: &SourceText,
    names: &'n BTreeMap<usize, &'n str>,
    reach: Reach,
) -> Option<Modules<'n>> {
    let text = source.as_str();
    let tags = Tags::new(path, text, reach);
    let (mut texts, mut runs) = (BTreeSet::new(), Vec::new());
    let (mut ending, mut is_setup) = (None, false);
    let mut scripts = Vec::new();
    let mut script = Canvas::new(source);
    let mut template = Canvas::new(source);
    let mut generics = Vec::new();
    for part in pieces(path, text) {
        let piece = &text[part.clone()];
        let is_open_tag = piece.starts_with('<') && !piece.starts_with("</");
        let tag_name = is_open_tag.then(|| &text[name_of(text, part.start)]);
        if tag_name == Some("script") {
            let begin = tag(text, part.start, false);
            let mut lang = "js";
            for Attribute { name, value } in attributes(text, part.start..begin, false) {
                match (&text[name], value) {
                    ("lang", Some(value)) => lang = &text[value],
                    ("generic", Some(value)) if !value.is_empty() => {
                        let mut generic = Canvas::new(source);
                        if !generic.take_generic(value) {
                            return None;
                        }
                        generics.push(generic);
                    }
                    ("setup", _) => is_setup = true,
                    _ => {}
                }
            }
            let lang = match lang {
                "ts" => "ts",
                "tsx" => "tsx",
                "js" => "js",
                "jsx" => "jsx",
                _ => return None,
            };
            ending = Some(merge_ending(ending, lang));
            let end = piece.strip_suffix("</script").map_or(0, str::len);
            let end = if end == 0 { part.end } else { part.start + end };
            if begin < end {
                script.take(begin..end, [";", ";"]);
                scripts.push(begin..end);
            }
        } else if tag_name == Some("style") {
            for value in bound(text, part) {
                template.take(value, ["(", ")"]);
            }
        } else if let Some(inside) = piece.strip_prefix("{{") {
            let inside = inside.strip_suffix("}}").unwrap_or(inside);
            let begin = part.start + 2;
            template.take(begin..begin + inside.len(), ["(", ")"]);
        } else if piece.starts_with('<') {
            let has_lang = |Attribute { name, .. }: Attribute| &text[name] == "lang";
            if tag_name == Some("template") && attributes(text, part.clone(), false).any(has_lang) {
                return None;
            }
            let own = name_of(text, part.start);
            if tags.is_element(&text[own.clone()]) && !reach.elements {
                texts.extend(names.range(own).map(|(at, _)| *at));
            }
            let taker = tags.taker(part.clone());
            for attribute in attributes(text, part.clone(), false) {
                texts.extend(tags.settled(taker, &attribute, names));
                let Attribute { name, value } = attribute;
                let called = &text[name];
                let Some(value) = value else { continue };
                if is_bound(called) || BOUND.contains(&called) {
                    if makes_text(called, &text[value.clone()]) {
                        runs.push(value);
                    }
                    continue;
                }
                if reach.everyone && can_run(called, &text[value.clone()]) {
                    continue;
                }
                // `column="total"` can be a key of a type, but `class="a total"` is only a text.
                let has_type = taker == Taker::Somebody || ["ref", "slot"].contains(&called);
                let is_text =
                    |(at, name): &(&usize, &&str)| !has_type || value != (**at..**at + name.len());
                let inside = names.range(value.clone()).filter(is_text);
                texts.extend(inside.map(|(at, _)| *at));
            }
            template.tag(part, names);
        }
    }
    // What a script without `setup` declares the template does not see.
    let ending = ending.unwrap_or("ts");
    // A type parameter in a setup tag can hide a declaration from the other script.
    if !generics.is_empty() {
        scripts.clear();
    }
    let mut out = Modules::new(names, &texts, scripts, runs);
    if is_setup {
        script.add(&template);
        out.add(path, ".oma", ending, &script, TAIL)?;
    } else {
        out.add(path, ".oma", ending, &script, TAIL)?;
        out.add(path, ".template.oma", ending, &template, TAIL)?;
    }
    let generic_ending = if ending == "tsx" { "tsx" } else { "ts" };
    for (index, generic) in generics.into_iter().enumerate() {
        let kind = if index == 0 {
            ".generic.oma".to_owned()
        } else {
            format!(".generic{index}.oma")
        };
        out.add(path, &kind, generic_ending, &generic, GENERIC_TAIL)?;
    }
    Some(out)
}

/// Behind every module. So nobody else sees what it declares.
pub const TAIL: &str = "\nexport {};";

/// The same behind the parameters of a type.
pub const GENERIC_TAIL: &str = "\n> = 0;\nexport {};";

/// Has an attribute of Vue with this name code as its value?
fn is_bound(name: &str) -> bool {
    name.starts_with([':', '@', '#', '.']) || name.starts_with("v-")
}

/// Others with code.
const BOUND: [&str; 2] = ["is", "slot-scope"];

/// Can the code of this attribute make a text that a browser runs? Behind words like `v-if` and `@click` Vue runs the
/// code itself, and what it makes is no text for anybody.
fn makes_text(name: &str, code: &str) -> bool {
    match name.strip_prefix("v-bind").unwrap_or(name) {
        // `v-bind="{ onclick: 'total()' }"`
        "" | "v-html" => true,
        ":key" | ":ref" => false,
        name => {
            let bound = name.strip_prefix([':', '.']);
            bound.is_some_and(|name| can_run(name, code))
        }
    }
}

/// Combines script languages across multiple `<script>` blocks without downgrading `ts`/`tsx` back to `js`.
fn merge_ending(current: Option<&'static str>, next: &'static str) -> &'static str {
    let has_ts = matches!(current, Some("ts" | "tsx")) || matches!(next, "ts" | "tsx");
    let has_jsx = matches!(current, Some("jsx" | "tsx")) || matches!(next, "jsx" | "tsx");
    match (has_ts, has_jsx) {
        (true, true) => "tsx",
        (true, false) => "ts",
        (false, true) => "jsx",
        (false, false) => "js",
    }
}

/// A text as long as the file, blank where nobody has written into it.
pub struct Canvas<'t> {
    source: &'t SourceText,
    units: Vec<u16>,
}

const BLANK: u16 = b' ' as u16;

fn is_line_end(unit: u16) -> bool {
    (*b"\n\r").map(u16::from).contains(&unit)
}

impl<'t> Canvas<'t> {
    pub fn new(source: &'t SourceText) -> Self {
        let units = source.as_str().encode_utf16();
        let units = units.map(|unit| if is_line_end(unit) { unit } else { BLANK });
        Self {
            source,
            units: units.collect(),
        }
    }

    /// From where to where a name stands that begins at this place in the file. Nothing when it is not here.
    fn place(&self, at: usize, name: &str) -> Option<Range<u32>> {
        let begin = self.source.to_utf16(at);
        let there = &self.units[begin as usize..];
        // In Svelte it can be `$total`.
        let mut names = [name.to_owned(), format!("${name}")].into_iter();
        let units: Vec<_> = names.find_map(|name| {
            let units: Vec<_> = name.encode_utf16().collect();
            there.starts_with(&units).then_some(units)
        })?;
        Some(begin..begin + u32::try_from(units.len()).ok()?)
    }

    pub fn put(&mut self, at: usize, text: &str) {
        let at = self.source.to_utf16(at) as usize;
        for (place, unit) in self.units[at..].iter_mut().zip(text.encode_utf16()) {
            *place = unit;
        }
    }

    fn put_utf16(&mut self, at: usize, text: &str) {
        for (place, unit) in self.units[at..].iter_mut().zip(text.encode_utf16()) {
            *place = unit;
        }
    }

    /// Takes over a part of the file. What is written around it takes the place of what stands there.
    /// Any trailing `//…` or unclosed `/*…` comment is left blank so it cannot swallow later code on the same line.
    pub fn take(&mut self, part: Range<usize>, [before, behind]: [&str; 2]) {
        let slice = &self.source.as_str()[part.clone()];
        let end = trailing_comment_start(slice).unwrap_or(slice.len());
        let begin = part.start - before.len();
        if before != ";" {
            self.end_before(begin);
        }
        self.put(begin, before);
        self.put(part.start, &slice[..end]);
        self.put(part.end, behind);
    }

    /// Ends what stands in front of this place, unless code ends right there. Otherwise `(one) (two)` calls `one`.
    fn end_before(&mut self, at: usize) {
        let front = self.source.to_utf16(at) as usize;
        let front = &mut self.units[..front];
        let last = front.iter_mut().rfind(|unit| !is_line_end(**unit));
        if let Some(blank) = last.filter(|unit| **unit == BLANK) {
            *blank = b';'.into();
        }
    }

    /// Writes `generic="T extends Cart"` as `type _<T extends Cart` in a dedicated canvas so it parses cleanly as
    /// TypeScript without corrupting the main script module. [`GENERIC_TAIL`] ends it.
    pub fn take_generic(&mut self, part: Range<usize>) -> bool {
        const PREFIX: &str = "type _<";
        let start = self.source.to_utf16(part.start) as usize;
        if start < PREFIX.len() {
            return false;
        }
        let slice = &self.source.as_str()[part.clone()];
        let end = trailing_comment_start(slice).unwrap_or(slice.len());
        self.put_utf16(start - PREFIX.len(), PREFIX);
        self.put(part.start, &slice[..end]);
        true
    }

    /// Writes a name at a place where the template can have it in another way.
    fn name(&mut self, at: usize, name: &str) {
        self.put(at - 1, ";");
        self.put(at, name);
    }

    /// Takes what is code in a tag of the template.
    fn tag(&mut self, tag: Range<usize>, names: &BTreeMap<usize, &str>) {
        let text = self.source.as_str();
        let own = name_of(text, tag.start);
        // `<total>` is an element of the browser, or it is called `Total`.
        let is_component =
            text[own.clone()].contains(|sign: char| sign.is_uppercase() || sign == '-');
        if let Some(name) = names.get(&own.start).filter(|_| is_component) {
            self.name(own.start, name);
        }
        for Attribute { name, value } in attributes(text, tag, false) {
            let called = &text[name.clone()];
            if called.starts_with("v-")
                && !called.starts_with(MODEL)
                && let Some(directive) = names.get(&name.start)
            {
                self.name(name.start, directive);
            }
            // `:[total]="1"`
            if let (Some(open), Some(close)) = (called.find('['), called.rfind(']'))
                && open < close
            {
                self.take(name.start + open + 1..name.start + close, ["(", ")"]);
            }
            match value {
                Some(value) if called.starts_with('@') || called.starts_with("v-on:") => {
                    // It can have statements, and what they declare holds only there.
                    let begins = |word| text[value.clone()].trim_start().starts_with(word);
                    let brackets = match ["{", "function", "async function"].iter().any(begins) {
                        true => ["(", ")"],
                        false => ["{", "}"],
                    };
                    self.take(value, brackets);
                }
                Some(value) if is_bound(called) || BOUND.contains(&called) => {
                    self.take(value.clone(), ["(", ")"]);
                    if called == "v-for" {
                        self.each(value);
                    }
                }
                None if called.starts_with(':') || called.starts_with("v-bind:") => {
                    // `:total` is the same as `:total="total"`.
                    let at = until(text, name.start, |sign| sign == ':') + 1;
                    if let Some(name) = names.get(&at) {
                        self.name(at, name);
                    }
                }
                _ => {}
            }
        }
    }

    /// `one of total` is no expression, but `one in total` is.
    fn each(&mut self, value: Range<usize>) {
        let mut words = outside(&self.source.as_str()[value.clone()], &["in", "of"]);
        if let Some(word) = words.next() {
            self.put(value.start + word.start, "in");
        }
    }

    /// Writes down what stands in another one, too.
    fn add(&mut self, other: &Self) {
        for (unit, other) in self.units.iter_mut().zip(&other.units) {
            if *other != BLANK {
                *unit = *other;
            }
        }
    }

    fn text(&self) -> String {
        String::from_utf16_lossy(&self.units)
    }
}

/// If `slice` ends in a single-line `//…` comment with no trailing line terminator, or an unclosed `/*…` comment,
/// returns its byte offset in `slice` so it can be left blank and cannot swallow code placed later on the same line.
fn trailing_comment_start(slice: &str) -> Option<usize> {
    let bytes = slice.as_bytes();
    let mut at = 0usize;
    let mut template_depths: Vec<usize> = Vec::new();
    let mut in_template = false;
    let mut regex_allowed = true;

    while at < bytes.len() {
        if in_template {
            match bytes[at] {
                b'\\' => {
                    at += 1;
                    if let Some(ch) = slice[at..].chars().next() {
                        at += ch.len_utf8();
                    }
                }
                b'`' => {
                    at += 1;
                    in_template = false;
                    regex_allowed = false;
                }
                b'$' if bytes.get(at + 1) == Some(&b'{') => {
                    at += 2;
                    template_depths.push(0);
                    in_template = false;
                    regex_allowed = true;
                }
                _ => at += slice[at..].chars().next().unwrap().len_utf8(),
            }
            continue;
        }

        if bytes[at] == b'/' && bytes.get(at + 1) == Some(&b'/') {
            match slice[at + 2..].find(['\n', '\r', '\u{2028}', '\u{2029}']) {
                Some(end) => {
                    let term = slice[at + 2 + end..].chars().next().unwrap().len_utf8();
                    at = at + 2 + end + term;
                    continue;
                }
                None => return Some(at),
            }
        }
        if bytes[at] == b'/' && bytes.get(at + 1) == Some(&b'*') {
            match slice[at + 2..].find("*/") {
                Some(end) => {
                    at = at + 2 + end + 2;
                    continue;
                }
                None => return Some(at),
            }
        }
        if bytes[at] == b'/'
            && regex_allowed
            && let Some(end) = regex_end(slice, at)
        {
            at = end;
            regex_allowed = false;
            continue;
        }

        let ch = slice[at..].chars().next().unwrap();
        match ch {
            c if c.is_whitespace() => at += c.len_utf8(),
            '\'' | '"' => {
                let mark = ch;
                at += 1;
                let mut escaped = false;
                while at < bytes.len() {
                    let next = slice[at..].chars().next().unwrap();
                    at += next.len_utf8();
                    if !escaped && (next == mark || next == '\n') {
                        break;
                    }
                    escaped = !escaped && next == '\\';
                }
                regex_allowed = false;
            }
            '`' => {
                at += 1;
                in_template = true;
            }
            '{' => {
                if let Some(depth) = template_depths.last_mut() {
                    *depth += 1;
                }
                at += 1;
                regex_allowed = true;
            }
            '}' => {
                at += 1;
                if let Some(depth) = template_depths.last_mut() {
                    if *depth == 0 {
                        template_depths.pop();
                        in_template = true;
                    } else {
                        *depth -= 1;
                    }
                }
                regex_allowed = true;
            }
            ')' | ']' => {
                at += 1;
                regex_allowed = false;
            }
            _ if in_name(ch) => {
                let end = slice[at..]
                    .find(|sign| !in_name(sign))
                    .unwrap_or(bytes.len() - at);
                let word = &slice[at..at + end];
                regex_allowed = matches!(
                    word,
                    "return"
                        | "case"
                        | "throw"
                        | "in"
                        | "of"
                        | "typeof"
                        | "void"
                        | "delete"
                        | "new"
                        | "yield"
                        | "await"
                        | "instanceof"
                        | "else"
                        | "do"
                );
                at += end;
            }
            _ => {
                at += ch.len_utf8();
                regex_allowed = true;
            }
        }
    }
    None
}

/// If a regex literal begins at `start` (pointing at `/`), returns the byte offset right behind its closing `/`.
fn regex_end(slice: &str, start: usize) -> Option<usize> {
    let bytes = slice.as_bytes();
    let mut at = start + 1;
    let mut in_class = false;
    let mut escaped = false;
    while at < bytes.len() {
        let ch = slice[at..].chars().next().unwrap();
        if matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
            return None;
        }
        at += ch.len_utf8();
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '[' => in_class = true,
            ']' => in_class = false,
            '/' if !in_class => return Some(at),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::mixed::places;

    /// Only those who import the symbol know it.
    const REACH: Reach = Reach {
        elements: false,
        by_value: true,
        everyone: false,
    };

    /// The modules of a file without their blanks. Each word of it has to stand where it did.
    fn read(name: &str, text: &str) -> Vec<String> {
        let path = ProjectPath::new("cart.vue").unwrap();
        let source = SourceText::new(text);
        let names = places(&path, text, &BTreeSet::from([name]));
        let modules = vue(&path, &source, &names, REACH).map_or(Vec::new(), |read| read.modules);
        let shown = modules.into_iter().map(|module| {
            let is_generic = module.path.as_str().contains(".generic");
            let tail = if is_generic { GENERIC_TAIL } else { TAIL };
            let (code, _) = module.text.rsplit_once(tail).unwrap();
            assert_eq!(code.encode_utf16().count(), text.encode_utf16().count());
            let units: Vec<_> = text.encode_utf16().collect();
            for (at, unit) in code.encode_utf16().enumerate() {
                let sign = char::from_u32(unit.into()).unwrap_or(' ');
                // `one of total` is written as `one in total`.
                let is_put = " ;(){}in".contains(sign)
                    || (is_generic && "type_<".contains(sign))
                    || name.contains(sign);
                assert!(is_put || units[at] == unit, "{at} in {code}");
            }
            let code: Vec<_> = code.split_whitespace().collect();
            format!("{}: {}", module.path, code.join(" "))
        });
        shown.collect()
    }

    #[test]
    fn a_script_and_its_template() {
        let text = "<script setup lang=\"ts\">const 🚀a = 1;</script>
            <template>
              <b :title=\"total\" title=\"the total\" @click=\"total++; go()\">{{ total }} total</b>
              <b v-for=\"one in total\" #item=\"{ total }\" v-if='total' :[total]=\"1\" v-else />
            </template>
            <style>b { width: v-bind(total); height: v-bind('total.a') } .total {}</style>";
        let wanted = "cart.vue.oma.ts: ;const 🚀a = 1;; ;(total) ;{total++; go()} ;( total ) \
            ;(one in total) ;({ total }) ;(total) ;(total);(1) ;(total) ;(total.a)";
        assert_eq!(read("total", text), [wanted]);
    }

    #[test]
    fn names_in_a_tag() {
        for (name, tag, wanted) in [
            (
                "CartItem",
                "<CartItem a=\"1\"></CartItem>",
                ";CartItem ;CartItem",
            ),
            ("CartItem", "<cart-item :a=\"1\" />", ";CartItem ;(1)"),
            ("CartItem", "<component is=\"CartItem\" />", ";(CartItem)"),
            ("total", "<total total=\"1\" :total=\"2\" total />", ";(2)"),
            ("total", "<b :total /><b v-bind:total>", ";total ;total"),
            ("cartTotal", "<b :cart-total />", ";cartTotal"),
            ("vFocus", "<input v-focus />", ";vFocus"),
            (
                "total",
                "<b @a=\"() => total\" @b=\"function () { total() }\" v-on=\"{ total }\" />",
                ";{() => total} ;(function () { total() }) ;({ total })",
            ),
            // Nothing is called with what stands behind it, also in the next line.
            (
                "total",
                "<b :total=\n\"total\">{{ total }}",
                "; (total) ;( total )",
            ),
            (
                "total",
                "<b v-for=\"[a, b] of total.of\" />",
                ";([a, b] in total.of)",
            ),
        ] {
            let text = format!("<script setup>\n</script>{tag}");
            let wanted = format!("cart.vue.oma.js: ; ; {wanted}");
            assert_eq!(read(name, &text), [wanted], "{tag}");
        }
    }

    /// Whatever stands in a file, its names keep their places.
    #[test]
    fn a_file_that_is_not_finished() {
        for (text, wanted) in [
            ("<b a]:[total ={{ :=total total= '", ""),
            ("<b :total", ";total"),
            ("<b :total=", ";("),
            ("<b :a='total", ";(total"),
            ("<b :[total", ""),
            ("{{ total", ";( total"),
            ("<style>a { b: v-bind('total", ";(total"),
            ("<Total", ""),
            ("<script setup>total", ";total"),
            ("<script setup", ""),
        ] {
            let read = read("total", text).join(" ");
            let code: Vec<_> = read
                .split(' ')
                .filter(|word| !word.starts_with("cart."))
                .collect();
            assert_eq!(code.join(" ").trim(), wanted, "{text}");
        }
    }

    /// The template sees only what the options of the component say.
    #[test]
    fn a_script_without_setup() {
        let text = "<script lang='tsx'>const total = 1;</script><b>{{ total }}</b>";
        let wanted = [
            "cart.vue.oma.tsx: ;const total = 1;;",
            "cart.vue.template.oma.tsx: ;( total )",
        ];
        assert_eq!(read("total", text), wanted);
        for text in [
            "<template lang=\"pug\">\nb= total\n</template>",
            "<script lang=\"coffee\">total = 1</script>",
        ] {
            assert!(read("total", text).is_empty(), "{text}");
        }
    }

    #[test]
    fn custom_tags_trailing_comments_generics_and_endings() {
        // Custom components starting with `style` or `script` keep their tags and attributes.
        let text = "<script setup lang=\"ts\"></script><style-guide :title=\"total\" /><script-loader :title=\"total\" />";
        assert_eq!(read("total", text), ["cart.vue.oma.ts: ;(total) ;(total)"]);
        assert_eq!(
            read("StyleGuide", "<script setup></script><style-guide />"),
            ["cart.vue.oma.js: ;StyleGuide"]
        );

        // Trailing `//` comments do not swallow subsequent code on the same line, while strings and regexes survive.
        let text = "<script setup lang=\"ts\">const u = \"https://a\"; const r = /a\\//; // end</script><template><b @click=\"go() // c\" :title=\"total\" />{{ total }}</template>";
        assert_eq!(
            read("total", text),
            [
                "cart.vue.oma.ts: ;const u = \"https://a\"; const r = /a\\//; ; ;{go() } ;(total) ;( total )"
            ]
        );

        // Second `<script setup>` without `lang` does not downgrade `ts`/`tsx` back to `js`.
        let text = "<script lang=\"ts\">export interface A {}</script><script setup>const a = total;</script>";
        assert_eq!(
            read("total", text),
            ["cart.vue.oma.ts: ;export interface A {}; ;const a = total;;"]
        );
        let text = "<script lang=\"tsx\">const a = 1;</script><script setup lang=\"ts\">const b = total;</script>";
        assert_eq!(
            read("total", text),
            ["cart.vue.oma.tsx: ;const a = 1;; ;const b = total;;"]
        );

        // `generic="..."` lives in its own module so it cannot break parsing of `<script setup>`.
        let text = "<script setup lang=\"ts\" generic=\"T extends Cart\">const a = total;</script>";
        assert_eq!(
            read("total", text),
            [
                "cart.vue.oma.ts: ;const a = total;;",
                "cart.vue.generic.oma.ts: type _<T extends Cart",
            ]
        );
    }
}
