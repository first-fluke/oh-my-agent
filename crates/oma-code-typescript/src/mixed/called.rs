//! What components of Vue are called in pages that do not import them.
//!
//! A script registers one for all pages: `app.component("CartRow", Row)`. Or a tool like Nuxt finds them in the folders of
//! an app and calls each like its file.

use std::collections::BTreeSet;

use oma_code_core::ProjectPath;
use rustc_hash::FxHashMap as HashMap;

use super::attributes::{Attribute, attributes};
use super::{scripts, tag};
use crate::statements::{DEFAULT, Reader, Token, in_name};

/// What a script gives to `app.component("CartRow", …)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Given {
    /// What the script has by this name.
    Name(String),
    /// The default export of a path.
    Path(String),
    /// Something that nobody can follow.
    Somehow,
}

/// What a script says about names of components. All names are as [`flat`] makes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saying {
    Name(String, Given),
    /// The beginning of a name that is computed: `panel` for `panel-${id}`. When that is empty, it can be any name.
    Front(String),
    /// What the settings of a tool put in front of every name.
    Prefix(String),
}

/// What several scripts say together.
#[derive(Debug, Default)]
pub struct Said {
    names: HashMap<String, Vec<(ProjectPath, Given)>>,
    fronts: BTreeSet<String>,
    prefixes: BTreeSet<String>,
}

impl Said {
    pub fn add(&mut self, file: &ProjectPath, all: Vec<Saying>) {
        for one in all {
            match one {
                Saying::Name(name, given) => {
                    let known = self.names.entry(name).or_default();
                    known.push((file.clone(), given));
                }
                Saying::Front(front) => {
                    self.fronts.insert(front);
                }
                Saying::Prefix(prefix) => {
                    self.prefixes.insert(prefix);
                }
            }
        }
    }

    /// Does nobody say anything about names?
    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && self.fronts.is_empty()
    }

    /// The scripts that register a component by this name, each with what it is.
    pub fn given(&self, name: &str) -> &[(ProjectPath, Given)] {
        self.names.get(name).map_or(&[], Vec::as_slice)
    }

    /// Can a script compute this name?
    pub fn is_computed(&self, name: &str) -> bool {
        self.fronts.iter().any(|front| name.starts_with(front))
    }

    /// Can a tool call the component in this file so? It takes the name of the file, and can put `Lazy`, a word from the
    /// settings and those of the folders around it in front.
    pub fn can_be_called(&self, file: &ProjectPath, name: &str) -> bool {
        let (folders, own) = split(file);
        let own = flat(own);
        let Some(front) = name.strip_suffix(own.as_str()).filter(|_| !own.is_empty()) else {
            return false;
        };
        let folders = words(folders);
        let fronts = [Some(front), front.strip_prefix("lazy")];
        fronts.into_iter().flatten().any(|front| {
            let prefixes = self.prefixes.iter();
            let mut behind = prefixes.filter_map(|one| front.strip_prefix(one.as_str()));
            is_made_of(front, &folders) || behind.any(|front| is_made_of(front, &folders))
        })
    }
}

/// How the name ends that a tool gives to the component in this file.
pub fn own_name(file: &ProjectPath) -> String {
    flat(split(file).1)
}

/// The folders around a component, and what it is called itself: `cart` and `Row` for `cart/Row.client.vue`, `ui` and
/// `cart` for `ui/cart/index.vue`.
fn split(file: &ProjectPath) -> (&str, &str) {
    let path = file.as_str().rsplit_once('.').unwrap_or_default().0;
    let kinds = [".client", ".server", ".global", ".island"];
    let found = kinds.iter().find_map(|kind| path.strip_suffix(kind));
    let path = found.unwrap_or(path);
    let path = path.strip_suffix("/index").unwrap_or(path);
    path.rsplit_once('/').unwrap_or(("", path))
}

/// What a script or a page says about names of components.
pub fn sayings(path: &ProjectPath, text: &str) -> Vec<Saying> {
    let mut out = Vec::new();
    for mut read in behind(text, ".component") {
        if read.token() == Token::Sign('(') {
            out.extend(registered(&mut read));
        }
    }
    // `interface GlobalComponents { CartRow: typeof import("./Row.vue")["default"] }`
    for read in behind(text, "GlobalComponents") {
        out.extend(typed(read));
    }
    let any = || Saying::Front(String::new());
    let has = |word: &'static str| behind(text, word).next().is_some();
    // `app.mixin({ components: { Row } })`
    out.extend((has(".mixin") && has("components")).then(any));
    // A module of Nuxt gives any name to any file. And `customElements.define("cart-row", CartRow)` makes a tag, too.
    let gives_any = has("addComponent") || has("components:extend");
    out.extend(gives_any.then(any));
    if gives_any || has("customElement") || has("customElements") {
        out.extend(names(text).map(|name| Saying::Name(flat(name), Given::Somehow)));
    }
    let tools = [
        "addComponentsDir",
        "components:dirs",
        "defineNuxtConfig",
        "defineNuxtModule",
        "unplugin-vue-components",
    ];
    if path.name().starts_with("nuxt.config") || tools.into_iter().any(has) {
        for mut read in behind(text, "prefix") {
            let is_quoted = text[read.at..].starts_with(['"', '\'']);
            read.at += usize::from(is_quoted);
            let prefix = match (read.token(), read.token()) {
                (Token::Sign(':'), Token::Text(prefix)) => Saying::Prefix(flat(prefix)),
                // `strategy: "prefix"` of another tool, and `prefix: "/"`, say nothing about names.
                (next, _) if is_quoted && next != Token::Sign(':') => continue,
                _ => any(),
            };
            out.extend((prefix != Saying::Prefix(String::new())).then_some(prefix));
        }
        // Another tool, or a function of the project, says to which file a name leads.
        out.extend(has("resolvers").then(any));
    }
    out
}

/// Does a page of Vue say that its component has this name? In its own template that counts first.
pub fn calls_itself(path: &ProjectPath, text: &str, name: &str) -> bool {
    // `<script setup name="CartRow">`
    let mut heads = scripts(path, text).map(|part| part.start..tag(text, part.start, false));
    let has_name = |one: Attribute| {
        let value = one.value.map_or("", |value| &text[value]);
        &text[one.name] == "name" && flat(value) == name
    };
    heads.any(|head| attributes(text, head, false).any(has_name))
        || behind(text, "name").any(|mut read| {
            // `"name": "CartRow"`
            read.at += usize::from(text[read.at..].starts_with(['"', '\'']));
            let is_given = read.token() == Token::Sign(':');
            is_given && matches!(read.token(), Token::Text(own) if flat(own) == name)
        })
}

/// Where a text goes on behind this word.
fn behind<'t>(text: &'t str, word: &'static str) -> impl Iterator<Item = Reader<'t>> {
    let ends = text.match_indices(word).map(move |(at, _)| at + word.len());
    let is_whole = move |at: &usize| {
        let before = &text[..at - word.len()];
        let is_begun = word.starts_with(in_name) && before.ends_with(in_name);
        !is_begun && !text[*at..].starts_with(in_name)
    };
    ends.filter(is_whole).map(move |at| Reader { text, at })
}

/// What stands behind the bracket in `app.component("CartRow", Row)`.
fn registered(read: &mut Reader) -> Option<Saying> {
    read.skip();
    let is_template = read.text[read.at..].starts_with('`');
    match read.token() {
        Token::Text(name) if is_template && name.contains("${") => {
            let front = name.split("${").next().unwrap_or_default();
            Some(Saying::Front(flat(front)))
        }
        Token::Text(name) => match read.token() {
            Token::Sign(',') => Some(Saying::Name(flat(name), given(read))),
            // `app.component("CartRow")` only asks for it.
            Token::Sign(')') => None,
            // `"panel-" + id`
            _ => Some(Saying::Front(flat(name))),
        },
        _ => Some(Saying::Front(String::new())),
    }
}

/// What stands behind the comma there.
fn given(read: &mut Reader) -> Given {
    match (read.token(), read.token()) {
        (Token::Word(name), Token::Sign(')' | ',') | Token::Word("as")) => {
            Given::Name(name.to_owned())
        }
        _ => Given::Somehow,
    }
}

/// The members of an interface that says what the components of an app are called.
fn typed(mut read: Reader) -> Vec<Saying> {
    let (mut out, mut before) = (Vec::new(), Token::End);
    // `extends Others<Cart>, cart.Components`
    while let Token::Word(_) | Token::Sign(',' | '.' | '<' | '>') = read.clone().token() {
        read.token();
    }
    if read.token() != Token::Sign('{') {
        return out;
    }
    let mut depth = 1;
    while depth > 0 {
        let token = read.token();
        match token {
            Token::End => break,
            Token::Sign('{' | '(' | '[') => depth += 1,
            Token::Sign('}' | ')' | ']') => depth -= 1,
            Token::Sign(':') if depth == 1 => {
                if let Token::Word(name) | Token::Text(name) = before {
                    out.push(Saying::Name(flat(name), of_type(read.clone())));
                }
            }
            _ => {}
        }
        before = token;
    }
    out
}

/// The path in `typeof import("./Row.vue")["default"]`, and the name in `typeof Row`.
fn of_type(mut read: Reader) -> Given {
    if read.token() != Token::Word("typeof") {
        return Given::Somehow;
    }
    let mut token = || read.token();
    match (token(), token(), token()) {
        (Token::Word("import"), Token::Sign('('), Token::Text(path)) => {
            let member = [token(), token(), token(), token()];
            let wanted = [
                Token::Sign(')'),
                Token::Sign('['),
                Token::Text(DEFAULT),
                Token::Sign(']'),
            ];
            match member == wanted {
                true => Given::Path(path.to_owned()),
                false => Given::Somehow,
            }
        }
        (Token::Word(name), next, _) if !matches!(next, Token::Sign('.' | '[' | '<')) => {
            Given::Name(name.to_owned())
        }
        _ => Given::Somehow,
    }
}

/// The texts of a script that can be the name of a component.
fn names(text: &str) -> impl Iterator<Item = &str> {
    let mut read = Reader { text, at: 0 };
    let tokens = std::iter::from_fn(move || Some(read.token()));
    let tokens = tokens.take_while(|token| *token != Token::End);
    tokens.filter_map(|token| match token {
        Token::Text(name) => {
            let mut signs = name.chars();
            let is_name = !name.is_empty() && signs.all(|sign| in_name(sign) || sign == '-');
            is_name.then_some(name)
        }
        _ => None,
    })
}

/// A name without its signs and in small letters. `cart-row`, `cartRow` and `CartRow` are the same.
pub fn flat(name: &str) -> String {
    let signs = name.chars().filter(|sign| sign.is_alphanumeric());
    signs.flat_map(char::to_lowercase).collect()
}

/// The words in the names of these folders, in small letters: `user`, `profile` and `ui` for `userProfile/ui`.
fn words(folders: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut is_small = false;
    for sign in folders.chars() {
        if !sign.is_alphanumeric() || sign.is_uppercase() && is_small {
            out.push(String::new());
        }
        is_small = !sign.is_uppercase();
        if sign.is_alphanumeric()
            && let Some(last) = out.last_mut()
        {
            last.extend(sign.to_lowercase());
        }
    }
    out.retain(|word| !word.is_empty());
    out
}

/// Can somebody write this text with some of these words, in their order?
fn is_made_of(text: &str, words: &[String]) -> bool {
    let mut firsts = words.iter().enumerate();
    text.is_empty()
        || firsts.any(|(at, word)| {
            let rest = text.strip_prefix(word.as_str());
            rest.is_some_and(|rest| is_made_of(rest, &words[at + 1..]))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(name: &str, given: &str) -> Saying {
        let given = match given {
            "" => Given::Somehow,
            path if path.starts_with('.') => Given::Path(path.to_owned()),
            name => Given::Name(name.to_owned()),
        };
        Saying::Name(name.to_owned(), given)
    }

    fn front(front: &str) -> Saying {
        Saying::Front(front.to_owned())
    }

    fn prefix(prefix: &str) -> Saying {
        Saying::Prefix(prefix.to_owned())
    }

    #[test]
    fn what_scripts_say() {
        for (text, wanted) in [
            (
                "app.component(\"CartRow\", Row)",
                vec![name("cartrow", "Row")],
            ),
            (
                "app.component('cart-row', Row as any).component(\"Other\", wrap(Row));",
                vec![name("cartrow", "Row"), name("other", "")],
            ),
            (
                "Vue.component(\"Row\", () => import(\"./Row.vue\"), { a: 1 })",
                vec![name("row", "")],
            ),
            // This one asks for it.
            ("const Row = app.component(\"Row\");", vec![]),
            ("app.component(`panel-${id}`, one)", vec![front("panel")]),
            ("app.component(\"panel-\" + id, one)", vec![front("panel")]),
            ("app.component(name, one)", vec![front("")]),
            ("app.component(one.name, one)", vec![front("")]),
            (
                "app.components; app.componentOf(\"Row\", Row); component(\"Row\", Row)",
                vec![],
            ),
            ("app.mixin({ components: { Row } })", vec![front("")]),
            ("app.mixin({ methods: {} })", vec![]),
            (
                "declare module \"vue\" { interface GlobalComponents extends Others {\n\
                 CartRow: typeof import(\"./Row.vue\")[\"default\"]; Other: typeof Row; 'a-b': DefineComponent<{ c: 1 }> } }",
                vec![
                    name("cartrow", "./Row.vue"),
                    name("other", "Row"),
                    name("ab", ""),
                ],
            ),
            (
                "GlobalComponents extends Others<Row> { Row: typeof import(\"./rows\").Row; Two: typeof rows.Two }",
                vec![name("row", ""), name("two", "")],
            ),
            (
                "customElements.define(\"cart-row\", CartRow)",
                vec![name("cartrow", "")],
            ),
            (
                "addComponent({ name: \"CartRow\", filePath })",
                vec![front(""), name("cartrow", "")],
            ),
            (
                "export default defineNuxtConfig({ components: [{ path: \"~/ui\", prefix: \"Ui\" }] })",
                vec![prefix("ui")],
            ),
            (
                "defineNuxtConfig({ prefix: own, i18n: { strategy: \"prefix\", prefix: \"/\" } })",
                vec![front("")],
            ),
            ("const settings = { prefix: \"Ui\" };", vec![]),
            (
                "import Components from \"unplugin-vue-components/vite\"; Components({ resolvers: [] })",
                vec![front("")],
            ),
        ] {
            let path = ProjectPath::new("src/main.ts").unwrap();
            assert_eq!(sayings(&path, text), wanted, "{text}");
        }
        let path = ProjectPath::new("nuxt.config.js").unwrap();
        let said = sayings(&path, "export default { components: { prefix: 'Ui' } }");
        assert_eq!(said, [prefix("ui")]);
    }

    #[test]
    fn what_a_page_calls_itself() {
        let path = ProjectPath::new("Page.vue").unwrap();
        for (text, expected) in [
            ("<script>export default { name: 'CartRow' }</script>", true),
            (
                "<script setup>defineOptions({ name: \"cart-row\" })</script>",
                true,
            ),
            ("<script lang=\"ts\" setup name=\"CartRow\"></script>", true),
            (
                "<script>export default { \"name\": \"CartRow\" }</script>",
                true,
            ),
            (
                "<script setup>defineOptions({ name: \"Row\" })</script>",
                false,
            ),
            ("<template><slot name=\"cart-row\" /></template>", false),
        ] {
            assert_eq!(calls_itself(&path, text, "cartrow"), expected, "{text}");
        }
    }

    #[test]
    fn what_a_file_can_be_called() {
        let mut said = Said::default();
        let settings = ProjectPath::new("nuxt.config.ts").unwrap();
        said.add(&settings, vec![prefix("my"), front("panel")]);
        for (path, names, others) in [
            (
                "components/cart/Row.vue",
                &["row", "cartrow", "lazycartrow", "mycartrow", "lazymyrow"][..],
                &["ow", "cart", "rowcart", "shoprow", "cartlazyrow"][..],
            ),
            (
                "app/components/userProfile/ui/CartRow.client.vue",
                &[
                    "cartrow",
                    "uicartrow",
                    "userprofileuicartrow",
                    "profilecartrow",
                ],
                &["row", "uiprofilecartrow", "cartrowclient"],
            ),
            (
                "components/cart/index.vue",
                &["cart", "componentscart"],
                &["index", "cartindex"],
            ),
            ("Row.vue", &["row", "lazyrow"], &["cartrow"]),
        ] {
            let path = ProjectPath::new(path).unwrap();
            for name in names {
                assert!(said.can_be_called(&path, name), "{path} {name}");
            }
            for name in others {
                assert!(!said.can_be_called(&path, name), "{path} {name}");
            }
        }
        assert!(said.is_computed("panelcart") && !said.is_computed("cartpanel"));
    }
}
