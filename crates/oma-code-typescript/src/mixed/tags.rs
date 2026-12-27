//! What a name in a tag of a page can mean: `total` in `<Cart :total="1" />`, `<b aria-total="1">` and `<slot total />`.
//!
//! An attribute belongs to the component that takes it, so its name can be a member of a type from anywhere. But an
//! element of the browser takes what the types of the framework say, and nobody asks for a member of those.

use std::collections::BTreeMap;
use std::ops::Range;

use oma_code_core::ProjectPath;

use super::attributes::{Attribute, attributes, name_of};
use super::{MODEL, Reach, flat, other_names, pieces, tag};
use crate::statements::{Reader, Token};

/// Whoever takes the attributes of a tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taker {
    /// The browser. Nothing in the repository says more about what `<p>` takes.
    Browser,
    /// `<slot total="1" />` makes a new object with this key, for whoever fills the slot.
    Slot,
    /// A component, or an element with a class of its own like `<cart-view>`.
    Somebody,
}

/// What a name in that of an attribute stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// What the tag takes: `total="1"`, `:total="1"`, `bind:total={sum}`.
    Attribute,
    /// The same, and a variable with this name: `:total`, `bind:total`.
    Short,
    /// What it gives: `@total="add"`, `on:total={add}`.
    Event,
    /// Code in which a variable can stand: `use:total`, `class:total`.
    Code,
    /// What only a type of the framework or of a component says: `#total`, `let:total`, `v-model.total`.
    Other,
    /// A word of the browser or of a style: `class:total={is}`.
    Word,
}

/// The tags of a page, and who takes what in them.
#[derive(Clone, Copy)]
pub struct Tags<'t> {
    path: &'t ProjectPath,
    text: &'t str,
    is_vue: bool,
    is_svelte: bool,
    reach: Reach,
    /// Does the page say with a type what its slots hand out?
    has_slots: bool,
}

impl<'t> Tags<'t> {
    pub fn new(path: &'t ProjectPath, text: &'t str, reach: Reach) -> Self {
        let kind = path.extension();
        Self {
            path,
            text,
            is_vue: kind == Some("vue"),
            is_svelte: kind == Some("svelte"),
            reach,
            has_slots: SLOTS.iter().any(|word| text.contains(word)),
        }
    }

    /// Who takes the attributes of this tag?
    pub fn taker(&self, tag: Range<usize>) -> Taker {
        let name = &self.text[name_of(self.text, tag.start)];
        if name == "slot" {
            return match self.has_slots {
                true => Taker::Somebody,
                false => Taker::Slot,
            };
        }
        let mut others = attributes(self.text, tag, self.is_svelte);
        // `<cart-view>` and `<b is="cart-view">` are some with a class, and in Vue they can be a component.
        let has_class = |one: Attribute| IS.contains(&&self.text[one.name]);
        let is_plain = is_known(name) || self.is_element(name) && !name.contains('-');
        match is_plain && !self.reach.elements && !others.any(has_class) {
            true => Taker::Browser,
            false => Taker::Somebody,
        }
    }

    /// Is a tag with this name an element of the browser? In Vue only its own names are, whatever else is called the
    /// same, and `<total>` is a component.
    pub fn is_element(&self, name: &str) -> bool {
        // For the others `<cart>` is one, but `<cart.Total>` is not.
        let is_small = name.starts_with(|sign: char| sign.is_ascii_lowercase());
        is_known(name) || !self.is_vue && is_small && !name.contains(['.', ':'])
    }

    /// The names of the question that components take in this page: where they stand, and the tag that has them. A tag
    /// that says in another way which component it is, like `<component :is="name">`, is not there.
    pub fn given(&self, names: &BTreeMap<usize, &str>) -> Vec<(usize, &'t str)> {
        let mut out = Vec::new();
        for part in pieces(self.path, self.text) {
            let is_tag = self.text[part.clone()].starts_with('<');
            if !is_tag || names.range(part.clone()).next().is_none() {
                continue;
            }
            let own = match self.is_vue {
                true => component(self.text, part.start).filter(|name| flat(name) != ANY),
                false => Some(&self.text[name_of(self.text, part.start)]),
            };
            let head = part.start..tag(self.text, part.start, self.is_svelte);
            let Some(own) = own.filter(|_| self.taker(head.clone()) == Taker::Somebody) else {
                continue;
            };
            for Attribute { name, value } in attributes(self.text, head, self.is_svelte) {
                let called = &self.text[name.clone()];
                let given = names.range(name.clone()).filter(|(at, one)| {
                    let begin = **at - name.start;
                    let part = begin..begin + self.written(**at, one).len();
                    // `{total}` is the same as `total={total}`.
                    let short = called.starts_with('{');
                    let short = short.then(|| called.trim_matches(['{', '}', ' ']));
                    let said = self.said(called, value.is_some()).into_iter();
                    let mut taken =
                        said.filter(|(said, _)| matches!(said, Said::Attribute | Said::Short));
                    short.is_some_and(|short| called.get(part.clone()) == Some(short))
                        || taken.any(|(_, one)| one == part)
                });
                out.extend(given.map(|(at, _)| (*at, own)));
            }
        }
        out
    }

    /// The places of these names in that of an attribute at which nothing can be the symbol.
    pub fn settled(
        &self,
        taker: Taker,
        attribute: &Attribute,
        names: &BTreeMap<usize, &str>,
    ) -> Vec<usize> {
        let called = attribute.name.clone();
        let names = names.range(called.clone()).filter(|(at, name)| {
            let end = **at + self.written(**at, name).len();
            let part = **at - called.start..end - called.start;
            !self.is_open(
                taker,
                &self.text[called.clone()],
                attribute.value.is_some(),
                &part,
            )
        });
        names.map(|(at, _)| *at).collect()
    }

    /// How a name of the question is written at this place: `cart-total` or `$cartTotal` for `cartTotal`.
    fn written(&self, at: usize, name: &str) -> String {
        let mut others = other_names(self.path, name).into_iter();
        let other = others.find(|other| self.text[at..].starts_with(other.as_str()));
        other.unwrap_or_else(|| name.to_owned())
    }

    /// Can a name of the question that stands here be that of a declaration? `called` is the name of an attribute, and
    /// `part` the place in it.
    fn is_open(&self, taker: Taker, called: &str, has_value: bool, part: &Range<usize>) -> bool {
        let said = self.said(called, has_value);
        let Some((said, _)) = said.into_iter().find(|(_, name)| name == part) else {
            // `aria-total` is no `total`, but in `use:cart.total` there is one.
            return self
                .code(called, has_value)
                .is_some_and(|code| code.contains(&part.start));
        };
        // Vue keeps these for itself, and no component gets them.
        let is_kept = self.is_vue && !self.reach.elements;
        let is_kept = is_kept && ["key", "ref"].contains(&&called[part.clone()]);
        match said {
            Said::Code | Said::Short => true,
            Said::Word => false,
            // What a tag takes or gives is a member of a type. A variable, a function or a type is none.
            _ if !self.reach.by_value => false,
            Said::Attribute => taker == Taker::Somebody && !is_kept,
            Said::Event => taker == Taker::Somebody,
            Said::Other => true,
        }
    }

    /// The names in that of an attribute, by their places in it.
    fn said(&self, called: &str, has_value: bool) -> Vec<(Said, Range<usize>)> {
        match (self.is_vue, self.is_svelte) {
            (true, _) => of_vue(called, has_value),
            (_, true) => vec![of_svelte(called, has_value)],
            _ => vec![(Said::Attribute, 0..called.len())],
        }
    }

    /// The code in the name of an attribute: `cart.total` in `use:cart.total` of Svelte and in `:[cart.total]` of Vue.
    pub fn code(&self, called: &str, has_value: bool) -> Option<Range<usize>> {
        if self.is_vue {
            return called.find('[').map(|begin| begin..called.len());
        }
        let (said, part) = self.is_svelte.then(|| of_svelte(called, has_value))?;
        matches!(said, Said::Code | Said::Short).then_some(part)
    }
}

/// With these an element says that it has a class.
const IS: [&str; 4] = ["is", ":is", "v-bind:is", "v-is"];

/// Is it the name of a type that says what elements of the browser take, in any of the frameworks?
pub fn is_of_elements(name: &str) -> bool {
    let ends = ["Attributes", "Elements", "ReservedProps"];
    let is_one = [
        "Element",
        "Events",
        "HTMLElementEventMap",
        // What Vue lets every component take.
        "AllowedComponentProps",
        "ComponentCustomProps",
        "VNodeProps",
    ];
    let is_one = is_one.contains(&name);
    // `<p .total="1">` of Vue sets what the element itself has.
    let is_class = name.starts_with("HTML") || name.starts_with("SVG");
    is_one || is_class && name.ends_with("Element") || ends.iter().any(|end| name.ends_with(end))
}

/// Has an interface in this text the members of another type, too, as with `interface HTMLAttributes<T> extends Cart {}`?
pub fn extends(text: &str) -> bool {
    let mut read = Reader { text, at: 0 };
    loop {
        match read.token() {
            Token::End => return false,
            Token::Word("interface") => {}
            _ => continue,
        }
        // In `Row<T extends Cart>` only the parameter has them.
        let mut depth = 0_usize;
        loop {
            match read.token() {
                Token::Sign('{' | '}' | ';') | Token::End => break,
                Token::Sign('<') => depth += 1,
                Token::Sign('>') => depth = depth.saturating_sub(1),
                Token::Word("extends") if depth == 0 => return true,
                _ => {}
            }
        }
    }
}

/// With these a page says what its slots hand out.
const SLOTS: [&str; 3] = ["defineSlots", "SlotsType", "$$Slots"];

/// Behind these words of Svelte stands a function.
const CODE: [&str; 5] = ["animate", "in", "out", "transition", "use"];

/// `v-model:total.trim` has an argument and a modifier, and so have the short forms like `:total`.
fn of_vue(called: &str, has_value: bool) -> Vec<(Said, Range<usize>)> {
    let until = |from: usize, signs: &[char]| {
        let end = called[from..].find(signs);
        end.map_or(called.len(), |end| from + end)
    };
    let (word, begin) = match called.chars().next() {
        Some(':' | '.') => ("v-bind", 1),
        Some('@') => ("v-on", 1),
        Some('#') => ("v-slot", 1),
        _ if called.starts_with("v-") => {
            let end = until(0, &[':', '.']);
            let has_argument = called[end..].starts_with(':');
            (&called[..end], end + usize::from(has_argument))
        }
        _ => return vec![(Said::Attribute, 0..called.len())],
    };
    // `@update:total` is what a `v-model:total` gives.
    let is_update = word == "v-on" && called[begin..].starts_with("update:");
    let begin = begin + if is_update { "update:".len() } else { 0 };
    // `#item.total` is one name.
    let end = match word {
        "v-slot" => called.len(),
        _ => until(begin, &['.']),
    };
    let said = match word {
        "v-bind" if !has_value => Said::Short,
        "v-bind" | MODEL => Said::Attribute,
        "v-on" => Said::Event,
        _ => Said::Other,
    };
    let mut all = vec![(said, begin..end)];
    if called.starts_with("v-") {
        // `v-model` is the prop `modelValue`, but `v-tip` is a variable `vTip`.
        let said = if word == MODEL { said } else { Said::Code };
        all.push((said, 0..until(0, &[':', '.'])));
    }
    if !["v-bind", "v-on"].contains(&word) {
        // Whoever has a `v-model` or a directive can say which ones it knows.
        let mut at = end;
        while at < called.len() {
            let next = until(at + 1, &['.']);
            all.push((Said::Other, at + 1..next));
            at = next;
        }
    }
    all
}

/// `on:total|once` has a word that says what follows, and modifiers.
fn of_svelte(called: &str, has_value: bool) -> (Said, Range<usize>) {
    let whole = (Said::Attribute, 0..called.len());
    let Some((word, rest)) = called.split_once(':') else {
        return whole;
    };
    let begin = word.len() + 1;
    let end = begin + rest.find('|').unwrap_or(rest.len());
    let said = match word {
        "bind" if !has_value => Said::Short,
        "bind" => Said::Attribute,
        "on" => Said::Event,
        "class" | "style" if has_value => Said::Word,
        "class" | "style" => Said::Code,
        "let" => Said::Other,
        _ if CODE.contains(&word) => Said::Code,
        // `xlink:href`
        _ => return whole,
    };
    (said, begin..end)
}

/// The names in the tags of a page that can mean a component. In Vue [`ANY`] is one that can be each of them.
pub fn components<'t>(path: &ProjectPath, text: &'t str) -> Vec<&'t str> {
    let is_vue = path.extension() == Some("vue");
    let mut out = Vec::new();
    for part in pieces(path, text) {
        if is_vue {
            out.extend(component(text, part.start));
            continue;
        }
        // `{rows.map((row) => <Row total={row} />)}`
        let tags = text[part.clone()].match_indices('<');
        let names = tags.map(|(at, _)| &text[name_of(text, part.start + at)]);
        out.extend(names.filter_map(|name| {
            let (front, rest) = name.split_once('.').unwrap_or((name, ""));
            (name.starts_with(char::is_uppercase) || !rest.is_empty()).then_some(front)
        }));
    }
    out
}

/// The same for the tag of a page of Vue that begins here.
fn component(text: &str, begin: usize) -> Option<&str> {
    if !text[begin..].starts_with('<') {
        return None;
    }
    let name = &text[name_of(text, begin)];
    let mut names = attributes(text, begin..tag(text, begin, false), false);
    // Inside of `<template lang="pug">` there are no such tags, but others. And see [`IS`].
    let is_any = names.any(|one| match name {
        "template" => &text[one.name] == "lang",
        _ => IS.contains(&&text[one.name]),
    });
    match is_any {
        true => Some(ANY),
        false => (!is_known(name) && !IN_VUE.contains(&flat(name).as_str())).then_some(name),
    }
}

/// `<component :is="name">` says somewhere else which component it is.
pub const ANY: &str = "component";

/// What Vue has itself, and what no tag is. The names are as [`flat`] makes them.
const IN_VUE: [&str; 10] = [
    "",
    "basetransition",
    "keepalive",
    "script",
    "slot",
    "style",
    "suspense",
    "teleport",
    "transition",
    "transitiongroup",
];

/// Is it the name of an element that every browser has?
fn is_known(name: &str) -> bool {
    let mut all = ELEMENTS.iter().flat_map(|names| names.split(' '));
    all.any(|one| one == name)
}

/// The elements that Vue knows. It never takes a component for one of these.
const ELEMENTS: [&str; 3] = [HTML, SVG, MATH];

/// `HTML_TAGS` in `@vue/shared`.
const HTML: &str = "html body base head link meta style title address article aside footer header hgroup h1 h2 h3 h4 h5 h6 \
    nav section div dd dl dt figcaption figure picture hr img li main ol p pre ul a b abbr bdi bdo br cite \
    code data dfn em i kbd mark q rp rt ruby s samp small span strong sub sup time u var wbr area audio map \
    track video embed object param source canvas script noscript del ins caption col colgroup table thead \
    tbody td th tr button datalist fieldset form input label legend meter optgroup option output progress \
    select textarea details dialog menu summary template blockquote iframe tfoot";

/// `SVG_TAGS`.
const SVG: &str = "svg animate animateMotion animateTransform circle clipPath color-profile defs desc discard ellipse \
    feBlend feColorMatrix feComponentTransfer feComposite feConvolveMatrix feDiffuseLighting \
    feDisplacementMap feDistantLight feDropShadow feFlood feFuncA feFuncB feFuncG feFuncR feGaussianBlur \
    feImage feMerge feMergeNode feMorphology feOffset fePointLight feSpecularLighting feSpotLight feTile \
    feTurbulence filter foreignObject g hatch hatchpath image line linearGradient marker mask mesh \
    meshgradient meshpatch meshrow metadata mpath path pattern polygon polyline radialGradient rect set \
    solidcolor stop switch symbol text textPath title tspan unknown use view";

/// `MATH_TAGS`.
const MATH: &str = "annotation annotation-xml maction maligngroup malignmark math menclose merror mfenced mfrac mfraction \
    mglyph mi mlabeledtr mlongdiv mmultiscripts mn mo mover mpadded mphantom mprescripts mroot mrow ms \
    mscarries mscarry msgroup msline mspace msqrt msrow mstack mstyle msub msubsup msup mtable mtd mtext mtr \
    munder munderover none semantics";

#[cfg(test)]
mod tests {
    use oma_code_core::SourceText;

    use super::super::{modules, places};
    use super::*;

    const MEMBER: Reach = Reach {
        elements: false,
        by_value: true,
        everyone: false,
    };

    /// At which places in this page can the name not be the symbol, whatever its types say? They have a `°` in front.
    #[track_caller]
    fn check(reach: Reach, path: &str, name: &str, marked: &str) {
        let text = marked.replace('°', "");
        let (path, source) = (ProjectPath::new(path).unwrap(), SourceText::new(&text));
        let names = places(&path, &text, &std::collections::BTreeSet::from([name]));
        let read = modules(&path, &source, &names, reach).unwrap();
        let in_code = |at: &usize| {
            let at = source.to_utf16(*at);
            let mut places = read.modules.iter().flat_map(|module| &module.places);
            places.any(|place| place.start == at)
        };
        let mut shown = text.clone();
        for at in names.keys().rev() {
            if !read.left.contains(at) && !in_code(at) {
                shown.insert(*at, '°');
            }
        }
        assert_eq!(shown, marked);
    }

    /// The same for each of these tags.
    #[track_caller]
    fn check_all(reach: Reach, path: &str, tags: &[&str]) {
        for tag in tags {
            check(reach, path, "total", tag);
        }
    }

    #[test]
    fn members_in_tags_of_vue() {
        check_all(
            MEMBER,
            "cart.vue",
            &[
                "<p °total=\"1\" :°total=\"1\" .°total=\"1\" v-bind:°total=\"1\" aria-°total=\"1\" data-°total=\"1\" />",
                "<p @°total=\"go\" v-on:°total.once=\"go\" @click.°total=\"go\" :a.°total=\"1\" @update:°total=\"go\" />",
                "<box total=\"1\" /><shop.Box total=\"1\" /><cart-box :total=\"1\" /><button is=\"cart-box\" total=\"1\" />",
                // This is a variable, too.
                "<p :total /><Row :total />",
                "<p v-tip:total /><p v-tip.total /><p v-tip:a.total /><p v-°total /><p v-°total:a.b=\"1\" />",
                "<p :[total]=\"1\" @[total].once=\"go\" #[a.total] v-tip:[total] />",
                "<template #total /><template v-slot:total /><template #°total.sum />",
                "<Row total=\"1\" :total=\"1\" @total=\"go\" v-model:total=\"a\" v-model.total=\"a\" v-model:a.b.total=\"a\" />",
                "<Row aria-°total=\"1\" :data-°total=\"1\" @a.°total=\"go\" :a.°total=\"1\" />",
                "<Row v-bind:total.sync=\"a\" :total.camel=\"1\" @update:total=\"go\" v-on:update:total.once=\"go\" />",
                "<component :is=\"a\" total=\"1\" /><p is=\"vue:row\" total=\"1\" /><cart-view total=\"1\" />",
                "<total></total>",
                "<slot °total=\"1\" :°total=\"1\" name=\"°total\" /><slot name=\"a\" :total />",
                "<script setup>defineSlots<Cart>()</script><slot total=\"1\" :total=\"1\" name=\"total\" />",
                "<p class=\"°total\" title=\"a °total b\" /><p slot=\"total\" /><p ref=\"total\" />",
                "<Row class=\"total\" title=\"a °total b\" />",
            ],
        );
        let page = "<input °v-model=\"a\" /><Row v-model=\"a\" /><Row v-model.trim=\"a\" :model-value=\"a\" />";
        check(MEMBER, "cart.vue", "modelValue", page);
        for name in ["key", "ref"] {
            let page = "<Row °key=\"1\" :°key=\"1\" /><Row :a-°key=\"1\" @key=\"go\" />";
            check(MEMBER, "cart.vue", name, &page.replace("key", name));
        }
        check(MEMBER, "cart.vue", "time", "<°time></°time><Time />");
        check(MEMBER, "cart.vue", "Time", "<time></time><Time />");
        for page in [
            "<p :°cart-total=\"1\" /><Row :cart-total=\"1\" cartTotal=\"1\" cart-total=\"1\" />",
            "<Row v-model:cart-total=\"a\" v-bind:cart-total.sync=\"a\" :cart-total.camel=\"1\" />",
            "<Row @update:cart-total=\"go\" :a-cart-total=\"1\" #a.°cart-total />",
        ] {
            check(MEMBER, "cart.vue", "cartTotal", page);
        }
    }

    #[test]
    fn members_in_tags_of_svelte() {
        check_all(
            MEMBER,
            "cart.svelte",
            &[
                "<p °total=\"1\" °total={1} aria-°total={1} --°total={1} bind:°total={a} on:°total={go} on:°total />",
                "<p class:°total={a} style:°total={a} on:click|°total={go} /><Row class:°total={a} />",
                "<p bind:total /><p class:total /><p style:total /><p use:total /><p in:total={a} />",
                "<p use:cart.total /><p transition:total|local /><p animate:total={{ a: 1 }} />",
                "<p let:total /><Row let:total />",
                "<Row total=\"1\" total={1} on:total={go} on:total bind:total={a} bind:total />",
                "<Row aria-°total={1} --°total={1} />",
                "<svelte:component this={a} total={1} /><cart-view total={1} /><p is=\"cart-view\" total />",
                "<box °total={1} /><shop.Box total={1} />",
                "<slot °total={1} name=\"°total\" />",
                "<script>interface $$Slots { a: Cart }</script><slot total={1} name=\"total\" />",
            ],
        );
    }

    #[test]
    fn members_in_tags_of_other_pages() {
        for path in ["cart.astro", "cart.mdx"] {
            check_all(
                MEMBER,
                path,
                &[
                    "<p °total=\"1\" °total={1} °total aria-°total={1} transition:°total=\"a\" />",
                    "<Row total=\"1\" total={1} /><Row total /><cart.Row total />",
                    "<Row aria-°total={1} client:°total=\"a\" />",
                    "<box °total={1} /><shop.box total={1} />",
                    "<cart-view total={1} /><p is=\"cart-view\" total />",
                    "<slot °total={1} name=\"°total\" />",
                ],
            );
        }
    }

    /// Whoever says what elements take can mean the member.
    #[test]
    fn members_that_elements_can_have() {
        let reach = Reach {
            elements: true,
            ..MEMBER
        };
        let page =
            "<p total=\"1\" :total=\"1\" @total=\"go\" aria-°total=\"1\" /><p class=\"total\" />";
        check(reach, "cart.vue", "total", page);
        check(reach, "cart.vue", "key", "<Row :key=\"1\" />");
        check(reach, "cart.vue", "time", "<time></time>");
        check(
            reach,
            "cart.svelte",
            "total",
            "<p total={1} on:total={go} bind:total={a} />",
        );
        check(
            reach,
            "cart.astro",
            "total",
            "<p total={1} aria-°total={1} />",
        );
    }

    /// Nobody gets to a variable, a function or a type by an attribute, but the short forms have a variable in them.
    #[test]
    fn others_in_tags() {
        let reach = Reach {
            by_value: false,
            ..MEMBER
        };
        check_all(
            reach,
            "cart.vue",
            &[
                "<Row °total=\"1\" :°total=\"1\" @°total=\"go\" #°total=\"a\" v-model:°total=\"a\" v-model.°total=\"a\" />",
                "<Row :total /><Row v-bind:total /><Row ref=\"total\" /><total />",
                "<Row :°total=\"total\" @°total=\"total\" v-tip:°total=\"total\" />",
            ],
        );
        check(
            reach,
            "cart.vue",
            "vTotal",
            "<p v-total /><p v-total:a.b=\"1\" />",
        );
        check_all(
            reach,
            "cart.svelte",
            &[
                "<Row °total={1} on:°total={go} on:°total bind:°total={a} let:°total class:°total={a} />",
                "<Row bind:total /><p class:total use:total use:cart.total /><Row {total} />",
            ],
        );
        check(
            reach,
            "cart.astro",
            "total",
            "<Row °total={1} °total /><Row total={total} />"
                .replace("total={total}", "°total={total}")
                .as_str(),
        );
    }

    #[test]
    fn tags_that_can_be_a_component() {
        let path = ProjectPath::new("cart.vue").unwrap();
        for (text, wanted) in [
            (
                "<template><Row /><cart-row></cart-row><p><time /></p><row></row></template>",
                &["Row", "cart-row", "row"][..],
            ),
            (
                "<slot /><Transition /><keep-alive><Teleport></Teleport></keep-alive>",
                &[],
            ),
            (
                "<component :is=\"a\" /><p is=\"vue:row\" />",
                &["component"; 2],
            ),
            (
                "<template lang=\"pug\">Row(:total=\"1\")</template>",
                &["component"],
            ),
            (
                "<script setup>const a = \"<Row />\";</script><style>Row {}</style>",
                &[],
            ),
        ] {
            let mut found = components(&path, text);
            found.dedup();
            let mut wanted = wanted.to_vec();
            wanted.dedup();
            assert_eq!(found, wanted, "{text}");
        }
        let path = ProjectPath::new("cart.mdx").unwrap();
        let text = "import a from './a'\n\n# Title\n\n<Row total={1}>\n<b>1</b> <shop.Cart />\n</Row>\n\n\
                    {rows.map((row) => <Line row={row} />)} `<No />`\n";
        let mut found = components(&path, text);
        found.sort_unstable();
        found.dedup();
        assert_eq!(found, ["Line", "Row", "shop"]);
    }

    #[test]
    fn who_says_what_elements_take() {
        for (text, expected) in [
            (
                "interface Row extends Cart {} interface Other { a: 1 }",
                true,
            ),
            (
                "interface Other { a: 1 } interface Row<T> extends Other<T>, Cart {}",
                true,
            ),
            ("interface Row<T extends Cart, F = () => 1> { a: T }", false),
            ("interface Row<T extends Cart> extends T {}", true),
            (
                "type A = Row; class B extends Cart {} interface Row { interface: 1 }",
                false,
            ),
        ] {
            assert_eq!(extends(text), expected, "{text}");
        }
        let all = [
            "Element",
            "HTMLAttributes",
            "SVGPathElement",
            "SvelteHTMLElements",
            "ReservedProps",
            "ComponentCustomProps",
            "Events",
        ];
        assert!(all.into_iter().all(is_of_elements));
        assert!(
            !["HTMLCart", "Cart", "CartProps", "CartEvents"]
                .into_iter()
                .any(is_of_elements)
        );
    }
}
