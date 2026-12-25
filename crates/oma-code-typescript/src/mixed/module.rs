//! A file like `cart.vue` as modules that TypeScript can read. So the compiler says which names the file declares
//! itself.
//!
//! Every sign keeps its place, and what is no code is blank. An expression in the template gets brackets in place of
//! what stands around it: `{{ cart.total }}` becomes ` ( cart.total ) `, and `<CartItem :sum="total">` becomes
//! `;CartItem      (total) `. What `v-for` and the pattern of a slot declare has no declaration there.

use std::collections::BTreeMap;
use std::ops::Range;

use oma_code_core::{ProjectPath, SourceText};

use super::attributes::{Attribute, attributes, bound, name_of, until};
use super::{pieces, tag};
use crate::statements::in_name;

pub struct Module {
    /// It lies beside the file, so its import paths mean the same.
    pub path: ProjectPath,
    pub text: String,
}

/// `names` are those that the question is about, by their places. A template can write them in another way,
/// `<cart-item>` for `CartItem`. Nothing when somebody has to know more than Vue to read the file.
pub fn modules(
    path: &ProjectPath,
    source: &SourceText,
    names: &BTreeMap<usize, &str>,
) -> Option<Vec<Module>> {
    if path.extension() != Some("vue") {
        return None;
    }
    let text = source.as_str();
    let (mut ending, mut is_setup) = (None, false);
    let mut script = Canvas::new(source);
    let mut template = Canvas::new(source);
    let mut generics = Vec::new();
    for part in pieces(path, text) {
        let piece = &text[part.clone()];
        let is_open_tag = piece.starts_with('<') && !piece.starts_with("</");
        let tag_name = is_open_tag.then(|| &text[name_of(text, part.start)]);
        if tag_name == Some("script") {
            let begin = tag(text, part.start);
            let mut lang = "js";
            for Attribute { name, value } in attributes(text, part.start..begin) {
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
            if tag_name == Some("template") && attributes(text, part.clone()).any(has_lang) {
                return None;
            }
            template.tag(part, names);
        }
    }
    // What a script without `setup` declares the template does not see.
    let ending = ending.unwrap_or("ts");
    let module = |kind: &str, ending: &str, canvas: Canvas, tail: &str| {
        Some(Module {
            path: ProjectPath::new(&format!("{path}{kind}.{ending}")).ok()?,
            // Then nobody else sees what it declares.
            text: canvas.text() + tail,
        })
    };
    let mut out = if is_setup {
        script.add(&template);
        vec![module(".oma", ending, script, "\nexport {};")?]
    } else {
        vec![
            module(".oma", ending, script, "\nexport {};")?,
            module(".template.oma", ending, template, "\nexport {};")?,
        ]
    };
    let generic_ending = if ending == "tsx" { "tsx" } else { "ts" };
    for (index, generic) in generics.into_iter().enumerate() {
        let kind = if index == 0 {
            ".generic.oma".to_owned()
        } else {
            format!(".generic{index}.oma")
        };
        out.push(module(
            &kind,
            generic_ending,
            generic,
            "\n> = 0;\nexport {};",
        )?);
    }
    Some(out)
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
struct Canvas<'t> {
    source: &'t SourceText,
    units: Vec<u16>,
}

const BLANK: u16 = b' ' as u16;

impl<'t> Canvas<'t> {
    fn new(source: &'t SourceText) -> Self {
        let is_end = |unit: &u16| [u16::from(b'\n'), u16::from(b'\r')].contains(unit);
        let units = source.as_str().encode_utf16();
        let units = units.map(|unit| if is_end(&unit) { unit } else { BLANK });
        Self {
            source,
            units: units.collect(),
        }
    }

    fn put(&mut self, at: usize, text: &str) {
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

    /// Takes over a part of the file. Each of the signs around it is written in place of one that stands there.
    /// Any trailing `//…` or unclosed `/*…` comment is left blank so it cannot swallow later code on the same line.
    fn take(&mut self, part: Range<usize>, [before, behind]: [&str; 2]) {
        let slice = &self.source.as_str()[part.clone()];
        let end = trailing_comment_start(slice).unwrap_or(slice.len());
        self.put(part.start - 1, before);
        self.put(part.start, &slice[..end]);
        self.put(part.end, behind);
    }

    /// Writes `generic="T extends Cart"` as `type _<T extends Cart` in a dedicated canvas so it parses cleanly as
    /// TypeScript without corrupting the main script module.
    fn take_generic(&mut self, part: Range<usize>) -> bool {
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
        for Attribute { name, value } in attributes(text, tag) {
            let called = &text[name.clone()];
            if called.starts_with("v-")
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
            let is_bound = called.starts_with([':', '@', '#', '.']) || called.starts_with("v-");
            match value {
                Some(value) if called.starts_with('@') || called.starts_with("v-on") => {
                    self.take(value, [";", ";"]);
                }
                Some(value) if is_bound || ["is", "slot-scope"].contains(&called) => {
                    self.take(value, ["(", ")"]);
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

    /// The modules of a file without their blanks. Each word of it has to stand where it did.
    fn read(name: &str, text: &str) -> Vec<String> {
        let path = ProjectPath::new("cart.vue").unwrap();
        let source = SourceText::new(text);
        let names = places(&path, text, &BTreeSet::from([name]));
        let modules = modules(&path, &source, &names).unwrap_or_default();
        let shown = modules.into_iter().map(|module| {
            let is_generic = module.path.as_str().contains(".generic");
            let tail = if is_generic {
                "\n> = 0;\nexport {};"
            } else {
                "\nexport {};"
            };
            let (code, _) = module.text.rsplit_once(tail).unwrap();
            assert_eq!(code.encode_utf16().count(), text.encode_utf16().count());
            let units: Vec<_> = text.encode_utf16().collect();
            for (at, unit) in code.encode_utf16().enumerate() {
                let sign = char::from_u32(unit.into()).unwrap_or(' ');
                let is_put = " ;()".contains(sign)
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
        let wanted = "cart.vue.oma.ts: ;const 🚀a = 1;; (total) ;total++; go(); ( total ) \
            (one in total) ({ total }) (total) (total) (1) (total) (total.a)";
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
            ("CartItem", "<cart-item :a=\"1\" />", ";CartItem (1)"),
            ("CartItem", "<component is=\"CartItem\" />", "(CartItem)"),
            ("total", "<total total=\"1\" :total=\"2\" total />", "(2)"),
            ("total", "<b :total /><b v-bind:total>", ";total ;total"),
            ("cartTotal", "<b :cart-total />", ";cartTotal"),
            ("vFocus", "<input v-focus />", ";vFocus"),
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
            ("<b :total=", "("),
            ("<b :a='total", "(total"),
            ("<b :[total", ""),
            ("{{ total", "( total"),
            ("<style>a { b: v-bind('total", "(total"),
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
            "cart.vue.template.oma.tsx: ( total )",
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
        assert_eq!(read("total", text), ["cart.vue.oma.ts: (total) (total)"]);
        assert_eq!(
            read("StyleGuide", "<script setup></script><style-guide />"),
            ["cart.vue.oma.js: ;StyleGuide"]
        );

        // Trailing `//` comments do not swallow subsequent code on the same line, while strings and regexes survive.
        let text = "<script setup lang=\"ts\">const u = \"https://a\"; const r = /a\\//; // end</script><template><b @click=\"go() // c\" :title=\"total\" />{{ total }}</template>";
        assert_eq!(
            read("total", text),
            [
                "cart.vue.oma.ts: ;const u = \"https://a\"; const r = /a\\//; ; ;go() ; (total) ( total )"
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
