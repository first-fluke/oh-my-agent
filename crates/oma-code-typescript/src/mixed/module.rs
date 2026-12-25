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
    for part in pieces(path, text) {
        let piece = &text[part.clone()];
        if piece.starts_with("<script") {
            let begin = tag(text, part.start);
            let mut lang = "js";
            for Attribute { name, value } in attributes(text, part.start..begin) {
                match (&text[name], value) {
                    ("lang", Some(value)) => lang = &text[value],
                    ("generic", Some(value)) => script.take(value, ["(", ")"]),
                    ("setup", _) => is_setup = true,
                    _ => {}
                }
            }
            if !["ts", "tsx", "js", "jsx"].contains(&lang) {
                return None;
            }
            ending = Some(lang);
            let end = piece.strip_suffix("</script").map_or(0, str::len);
            let end = if end == 0 { part.end } else { part.start + end };
            if begin < end {
                script.take(begin..end, [";", ";"]);
            }
        } else if piece.starts_with("<style") {
            for value in bound(text, part) {
                template.take(value, ["(", ")"]);
            }
        } else if let Some(inside) = piece.strip_prefix("{{") {
            let inside = inside.strip_suffix("}}").unwrap_or(inside);
            let begin = part.start + 2;
            template.take(begin..begin + inside.len(), ["(", ")"]);
        } else if piece.starts_with('<') {
            let has_lang = |Attribute { name, .. }: Attribute| &text[name] == "lang";
            if piece.starts_with("<template") && attributes(text, part.clone()).any(has_lang) {
                return None;
            }
            template.tag(part, names);
        }
    }
    // What a script without `setup` declares the template does not see.
    let ending = ending.unwrap_or("ts");
    let module = |kind: &str, canvas: Canvas| {
        Some(Module {
            path: ProjectPath::new(&format!("{path}{kind}.{ending}")).ok()?,
            // Then nobody else sees what it declares.
            text: canvas.text() + "\nexport {};",
        })
    };
    if is_setup {
        script.add(&template);
        return Some(vec![module(".oma", script)?]);
    }
    Some(vec![
        module(".oma", script)?,
        module(".template.oma", template)?,
    ])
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

    /// Takes over a part of the file. Each of the signs around it is written in place of one that stands there.
    fn take(&mut self, part: Range<usize>, [before, behind]: [&str; 2]) {
        self.put(part.start - 1, before);
        self.put(part.start, &self.source.as_str()[part.clone()]);
        self.put(part.end, behind);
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
            let (code, _) = module.text.rsplit_once("\nexport {};").unwrap();
            assert_eq!(code.encode_utf16().count(), text.encode_utf16().count());
            let units: Vec<_> = text.encode_utf16().collect();
            for (at, unit) in code.encode_utf16().enumerate() {
                let sign = char::from_u32(unit.into()).unwrap_or(' ');
                let is_put = " ;()".contains(sign) || name.contains(sign);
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
}
