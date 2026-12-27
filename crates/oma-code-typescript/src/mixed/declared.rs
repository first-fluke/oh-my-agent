//! What a page like `cart.vue` declares itself.
//!
//! Only the compiler of the framework knows what every name in a page means. But sometimes the page says it itself: with
//! `defineProps<{ total: number }>()` the word `total` in the template is this prop, and with `const total = 1` it is this
//! variable. What a page declares is its own, so a member of a type from elsewhere that is called the same is another one.
//!
//! Check the text of the page before adding framework declarations to its script. A value or type has a member of its
//! own only when every variable or type with this name in the page has it. One can hide another:
//! `v-for="row in carts"` beside `const row: Row = …`.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::ops::Range;

use oma_code_core::ProjectPath;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::attributes::{Attribute, attributes, name_of};
use super::page::{behind, word_of_svelte};
use super::tags::{Tags, Taker};
use super::{Reach, outside, pieces, scripts, tag};
use crate::class::is_class;
use crate::doubt::is_function;
use crate::pinned::{Kind, Part};
use crate::role::Role;
use crate::statements::{Reader, Token};
use crate::tree::{Node, Tree};
use crate::walk::guards::{is_constructor, way};

/// What says of its name that it is something new.
const DECLARING: [Kind; 19] = [
    Kind::BINDING_ELEMENT,
    Kind::CLASS_DECLARATION,
    Kind::CLASS_EXPRESSION,
    Kind::ENUM_DECLARATION,
    Kind::ENUM_MEMBER,
    Kind::FUNCTION_DECLARATION,
    Kind::FUNCTION_EXPRESSION,
    Kind::GET_ACCESSOR,
    Kind::INTERFACE_DECLARATION,
    Kind::METHOD_DECLARATION,
    Kind::METHOD_SIGNATURE,
    Kind::NAMED_TUPLE_MEMBER,
    Kind::PARAMETER,
    Kind::PROPERTY_DECLARATION,
    Kind::PROPERTY_SIGNATURE,
    Kind::SET_ACCESSOR,
    Kind::TYPE_ALIAS_DECLARATION,
    Kind::TYPE_PARAMETER,
    Kind::VARIABLE_DECLARATION,
];

/// Does this give something its name, whatever it is and wherever that comes from?
pub fn gives_name(node: Node) -> bool {
    NAMING.contains(&node.kind())
}

/// Supply only the names the framework adds to a typed script. A declaration in the file always wins.
/// The final export still has to be last, so a broken script cannot pass the check in `references/pages.rs`.
pub fn framework(
    path: &ProjectPath,
    source: &str,
    tree: &Tree,
    scripts: &[Range<u32>],
) -> Option<String> {
    let known: &[(&str, &str)] = match path.extension()? {
        "vue" => VUE,
        "svelte" => SVELTE,
        "astro" => &[("Astro", "declare const Astro: { props: Props };")],
        _ => return None,
    };
    let root = tree.root();
    let code = root.text();
    let stores = path.extension() == Some("svelte") && code.contains('$');
    if !stores && !known.iter().any(|(name, _)| code.contains(name))
        || path.extension() == Some("vue") && !super::has_setup(path, source)
    {
        return None;
    }
    let mut used = BTreeSet::new();
    let mut own = BTreeSet::new();
    // A runtime declaration or withDefaults can change the identity of the props. Keep the framework's own overload.
    let mut needs_vue = code.contains("withDefaults");
    let mut has_props = false;
    for node in root.below() {
        if !node.is_word() {
            continue;
        }
        let word = node.text();
        if !stores && word != "Props" && !known.iter().any(|(name, _)| word == *name)
            || !scripts
                .iter()
                .any(|script| script.contains(&node.word().start))
        {
            continue;
        }
        let parent = node.parent();
        needs_vue |= word == "defineProps"
            && parent.kind() == Kind::CALL_EXPRESSION
            && parent.child(Part::TypeArguments).is_missing();
        if gives_name(parent) && parent.child(Part::Name) == node {
            // Only a local type or import tells Astro what this particular page takes.
            let type_ = matches!(
                parent.kind(),
                Kind::TYPE_ALIAS_DECLARATION | Kind::INTERFACE_DECLARATION
            );
            has_props |= word == "Props" && (is_import(parent) || type_ && parent.parent() == root);
            own.insert(word);
        } else if matches!(Role::of(node), Role::Name) {
            used.insert(word);
        }
    }
    let mut extra = String::new();
    for &(name, declaration) in known {
        if used.contains(name)
            && !own.contains(name)
            && (name != "Astro" || has_props)
            && (name != "defineProps" || !needs_vue)
        {
            extra.push('\n');
            extra.push_str(declaration);
        }
    }
    if stores {
        // In the script a dollar name reads the value delivered by a declared store's subscribe callback.
        for word in used.difference(&own) {
            let Some(store) = word.strip_prefix('$') else {
                continue;
            };
            if !store.is_empty()
                && !store.starts_with('$')
                && own.contains(store)
                && !known.iter().any(|(name, _)| word.as_ref() == *name)
            {
                extra.push_str(&format!("\ndeclare let {word}: typeof {store} extends {{ subscribe(run: (value: infer V) => void): unknown }} ? V : any;"));
            }
        }
    }
    if extra.is_empty() {
        return None;
    }
    let tail = super::module::TAIL;
    Some(format!("{}{extra}{tail}", code.strip_suffix(tail)?))
}

// Only the type argument promises the shape. A runtime option or withDefaults can give a prop a new declaration.
const VUE: &[(&str, &str)] = &[
    ("defineProps", "declare function defineProps<T = any>(): T;"),
    ("defineSlots", "declare function defineSlots<T = any>(): T;"),
    // A model is a ref and can also be taken apart into that ref and a map of modifiers.
    ("defineModel", "declare function defineModel<T = any>(
        name?: string | { default?: T | (() => T); required?: boolean },
        options?: { default?: T | (() => T); required?: boolean; get?(value: T): T; set?(value: T): T }
    ): { value: T } & [{ value: T }, Record<string, boolean | undefined>];"),
    // A callable signature is used directly. A map of tuples gives the arguments for the selected event.
    ("defineEmits", "declare function defineEmits<T = any>(events?: unknown):
        T extends (...args: any[]) => any ? T :
        <K extends keyof T>(event: K, ...args: T[K] extends readonly unknown[] ? T[K] : never) => void;"),
];

// State and derived values have the type of the value they hold. A bindable default has no contextual prop type.
const SVELTE: &[(&str, &str)] = &[
    // The id of a component belongs to the rune itself, even when a prop is also called id.
    (
        "$props",
        "declare function $props(): any;
        declare namespace $props { function id(): string; }",
    ),
    (
        "$state",
        "declare function $state<T>(value: T): T;
        declare function $state<T>(): T | undefined;
        declare namespace $state {
            function raw<T>(value: T): T;
            function raw<T>(): T | undefined;
            function snapshot<T>(value: T): T extends { toJSON(): infer R } ? R : T;
        }",
    ),
    (
        "$derived",
        "declare function $derived<T>(value: T): T;
        declare namespace $derived { function by<T>(compute: () => T): T; }",
    ),
    ("$bindable", "declare function $bindable<T>(value?: T): T;"),
    (
        "$effect",
        "declare function $effect(run: () => void): void;
        declare namespace $effect { function pre(run: () => void): void; }",
    ),
    (
        "$inspect",
        "declare function $inspect(...values: unknown[]): any;",
    ),
];

/// Only an unshadowed top-level macro with one explicit type describes the whole props object.
pub fn props_type(script: &Tree, end: u32) -> Option<Range<u32>> {
    let root = script.root();
    if root.has_mistake()
        || root.below().any(|node| {
            node.end() <= end && gives_name(node) && node.child(Part::Name).text() == "defineProps"
        })
    {
        return None;
    }
    let calls = root
        .below()
        .filter(|node| node.kind() == Kind::CALL_EXPRESSION && node.end() <= end);
    let mut calls = calls.filter(|call| call.child(Part::Expression).text() == "defineProps");
    let call = calls.next()?;
    if calls.next().is_some()
        || call
            .above()
            .any(|one| is_function(one) || one.kind() == Kind::CALL_EXPRESSION)
    {
        return None;
    }
    let mut args = call.child(Part::TypeArguments).children();
    let type_ = args.next()?;
    args.next().is_none().then(|| type_.begin()..type_.end())
}

/// Do two scripts of a page declare the same name? Each has a scope of its own, but as one module the first name wins.
/// `scripts`: where they stand.
pub fn has_twice(root: Node, scripts: &[Range<u32>]) -> bool {
    if scripts.len() < 2 {
        return false;
    }
    let is_scope = |of: &Node| {
        let is_inner =
            is_function(*of) || is_class(*of) || of.kind() == Kind::TYPE_ALIAS_DECLARATION;
        is_inner || BLOCKS.contains(&of.kind())
    };
    let is_outermost = |one: &Node| {
        let around = one.above().find(is_scope);
        around.is_none_or(|of| of.kind() == Kind::SOURCE_FILE)
    };
    let all = root.below().filter(|one| gives_name(*one));
    let mut all = all
        .filter(is_outermost)
        .filter(|one| one.child(Part::Name).is_word());
    let mut seen = HashMap::default();
    all.any(|one| {
        let script = scripts.iter().position(|part| part.contains(&one.begin()));
        let name = one.child(Part::Name).text().into_owned();
        let other = seen.insert(name, script);
        other.is_some_and(|other| other != script)
    })
}

/// What gives a name to a value, a type or both, wherever that comes from.
const NAMING: [Kind; 17] = [
    Kind::BINDING_ELEMENT,
    Kind::CLASS_DECLARATION,
    Kind::CLASS_EXPRESSION,
    Kind::ENUM_DECLARATION,
    Kind::FUNCTION_DECLARATION,
    Kind::FUNCTION_EXPRESSION,
    Kind::IMPORT_CLAUSE,
    Kind::IMPORT_EQUALS_DECLARATION,
    Kind::IMPORT_SPECIFIER,
    Kind::INTERFACE_DECLARATION,
    Kind::JS_TYPE_ALIAS_DECLARATION,
    Kind::MODULE_DECLARATION,
    Kind::NAMESPACE_IMPORT,
    Kind::PARAMETER,
    Kind::TYPE_ALIAS_DECLARATION,
    Kind::TYPE_PARAMETER,
    Kind::VARIABLE_DECLARATION,
];

/// Does it only say where something comes from?
fn is_import(node: Node) -> bool {
    IMPORTS.contains(&node.kind())
}

const IMPORTS: [Kind; 4] = [
    Kind::IMPORT_CLAUSE,
    Kind::IMPORT_EQUALS_DECLARATION,
    Kind::IMPORT_SPECIFIER,
    Kind::NAMESPACE_IMPORT,
];

/// Where the variables hold that are declared directly in it.
const BLOCKS: [Kind; 7] = [
    Kind::BLOCK,
    Kind::CASE_BLOCK,
    Kind::FOR_IN_STATEMENT,
    Kind::FOR_OF_STATEMENT,
    Kind::FOR_STATEMENT,
    Kind::MODULE_BLOCK,
    Kind::SOURCE_FILE,
];

/// Types of the language that have only members of the type that they get.
const SAME: [&str; 6] = [
    "NonNullable",
    "Omit",
    "Partial",
    "Pick",
    "Readonly",
    "Required",
];

/// How many types can stand for each other in one page. Those that name themselves would have no end.
const DEEP: usize = 9;

/// What a page declares, for the names in one of its modules.
pub struct Declared<'t> {
    kind: &'t str,
    path: &'t ProjectPath,
    text: &'t str,
    module: &'t Tree,
    /// Can a declaration be missing in the trees, or be another one? That is so with a mistake.
    is_broken: bool,
    /// Where the tags of the page have their names, and what components take.
    tags: Vec<Range<usize>>,
    /// What says which props a page of Vue has.
    props: Vec<Node<'t>>,
    /// What gives something a name in the module, by that name.
    named: HashMap<Cow<'t, str>, Vec<Node<'t>>>,
    /// The words with which tags and blocks declare something: `v-for="row in rows"`, `{#each rows as row}`. In the
    /// tree of the module they do not.
    others: BTreeSet<&'t str>,
    /// The ways to the values that a function or a class can say something about: `row` with `isCart(row)` and with
    /// `row instanceof Basket`.
    tested: HashSet<String>,
}

impl<'t> Declared<'t> {
    /// The same where nobody asks for a name in a tag.
    pub fn of(path: &'t ProjectPath, text: &'t str, script: &'t Tree, module: &'t Tree) -> Self {
        let reach = Reach {
            elements: false,
            by_value: true,
            everyone: false,
        };
        let tags = Tags::new(path, text, reach);
        Self::new(path, text, tags, &BTreeSet::new(), script, module)
    }

    /// `script`: the module of the page that has its scripts. It can be the same one. `settled`: where a name in a tag is a
    /// prop that a component declares itself.
    pub fn new(
        path: &'t ProjectPath,
        text: &'t str,
        tags: Tags,
        settled: &BTreeSet<usize>,
        script: &'t Tree,
        module: &'t Tree,
    ) -> Self {
        let kind = path.extension().unwrap_or_default();
        let mut page = Self {
            kind,
            path,
            text,
            module,
            is_broken: script.root().has_mistake() || module.root().has_mistake(),
            tags: Vec::new(),
            props: Vec::new(),
            named: HashMap::default(),
            others: given_in_tags(path, text),
            tested: HashSet::default(),
        };
        let is_svelte = kind == "svelte";
        for part in pieces(path, text) {
            if !text[part.clone()].starts_with('<') {
                continue;
            }
            page.tags.push(name_of(text, part.start));
            let head = part.start..tag(text, part.start, is_svelte);
            if tags.taker(head.clone()) != Taker::Somebody {
                continue;
            }
            let names = attributes(text, head, is_svelte).map(|one| one.name);
            let names = names.filter(|name| {
                let is_settled = settled.range(name.clone()).next().is_some();
                !is_settled && !text[name.clone()].starts_with("{...")
            });
            page.tags.extend(names);
        }
        for node in module.root().below() {
            let name = node.child(Part::Name);
            if gives_name(node) && name.is_word() {
                page.named.entry(name.text()).or_default().push(node);
            }
            page.tested.extend(tested(node).filter_map(way));
        }
        if kind == "vue" {
            page.props
                .extend(script.root().below().filter(|one| has_props(*one)));
        }
        page
    }

    /// Does the page say itself what a name is, and so that it is no member of a type from elsewhere? The name begins at
    /// `at` in the page and ends at `end` in the module.
    pub fn has(&self, at: usize, end: u32) -> bool {
        // `<Cart :total>` in Vue and `<Cart {total}>` in Svelte name a variable of the page, and a prop of `Cart`, too.
        if self.is_broken || self.tags.iter().any(|name| name.contains(&at)) {
            return false;
        }
        let name = self.module.name_at(end);
        !name.is_missing() && self.says(name)
    }

    /// Is a name in the template of a page of Vue a prop that the page declares itself? That one counts before what a tool
    /// like Nuxt brings in, which only stands in for what the component does not have. Its script knows no props by name.
    pub fn is_prop(&self, at: usize, end: u32) -> bool {
        let name = self.module.name_at(end);
        let is_variable = match Role::of(name) {
            Role::Name => true,
            Role::Key(_) => name.parent().kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT,
            _ => false,
        };
        let is_in_script = || scripts(self.path, self.text).any(|part| part.contains(&at));
        is_variable && !self.is_broken && self.has_prop(&name.text()) && !is_in_script()
    }

    fn says(&self, name: Node) -> bool {
        let is_open = |one: Node| one.kind() == Kind::MODULE_DECLARATION;
        match Role::of(name) {
            Role::Name => {
                let of = name.parent();
                match of.child(Part::Name) == name {
                    // `declare global { interface Cart { total: number } }` adds to a type that everybody has.
                    true => {
                        let is_open = name.above().any(is_open) || self.is_inherited(name);
                        DECLARING.contains(&of.kind()) && !is_open
                    }
                    // Whichever variable it is, none is a member of something.
                    false => {
                        let text = name.text();
                        self.has_variable(name) || !self.is_imported(&text) && self.has_prop(&text)
                    }
                }
            }
            Role::Property(of) => self.gives(of, &name.text(), DEEP),
            Role::Taken(pattern) => {
                let of = pattern.parent();
                let is_variable = of.kind() == Kind::VARIABLE_DECLARATION;
                match of.child(Part::Type) {
                    type_ if !type_.is_missing() => self.is_own(type_, &name.text()),
                    _ => is_variable && self.gives(of.child(Part::Initializer), &name.text(), DEEP),
                }
            }
            Role::Key(object) => {
                // `{ total }` is the variable, too.
                let is_short = name.parent().kind() == Kind::SHORTHAND_PROPERTY_ASSIGNMENT;
                self.takes(object, &name.text()) && (!is_short || self.has_variable(name))
            }
            _ => false,
        }
    }

    /// Can a member that is declared by this name be that of another type, too? With `interface Props extends Cart` it can,
    /// and in a class that extends or implements something.
    pub fn is_inherited(&self, member: Node) -> bool {
        let of = member.parent().parent();
        match of.kind() {
            Kind::INTERFACE_DECLARATION => {
                // Two that are called the same and stand side by side are one.
                let same = self.named.get(&*of.child(Part::Name).text());
                let same = same.into_iter().flatten();
                let same = same.filter(|one| one.parent() == of.parent());
                let mut bases = same.flat_map(|one| bases(*one));
                bases.any(|base| self.member(base, &member.text(), DEEP).is_none())
            }
            Kind::CLASS_DECLARATION | Kind::CLASS_EXPRESSION => bases(of).next().is_some(),
            _ => false,
        }
    }

    /// Does this component say itself that it has a prop with this name?
    pub fn declares(&self, prop: &str) -> bool {
        !self.is_broken
            && match self.kind {
                "vue" => is_whole(self.module.root()) && self.has_prop(prop),
                "svelte" => self.exports(prop),
                "astro" => self.declared("Props", prop, DEEP) == Some(true),
                _ => false,
            }
    }

    /// `export let total` and `let { total }: { total: number } = $props()` in a component of Svelte.
    fn exports(&self, prop: &str) -> bool {
        // `interface $$Props extends Cart` says more than the variables do, and so does a comment with a type.
        let says_more = ["$$Props", "@type", "@props", "@satisfies"];
        if says_more.iter().any(|word| self.text.contains(word)) {
            return false;
        }
        exports(self.path, self.text, prop)
            || self.module.root().below().any(|one| {
                if one.kind() != Kind::VARIABLE_DECLARATION {
                    return false;
                }
                let type_ = one.child(Part::Type);
                let call = one.child(Part::Initializer);
                if call.child(Part::Expression).text() != "$props" {
                    return false;
                }
                if !type_.is_missing() {
                    return self.is_own(type_, prop);
                }
                // Without a type the pattern says which ones there are.
                one.child(Part::Name).children().any(|one| {
                    let key = one.child(Part::PropertyName);
                    let key = if key.is_missing() {
                        one.child(Part::Name)
                    } else {
                        key
                    };
                    key.text() == prop && one.child(Part::DotDotDotToken).is_missing()
                })
            })
    }

    /// Does the page of Vue declare a prop with this name, and nobody else can have declared it, too?
    fn has_prop(&self, name: &str) -> bool {
        let all = self.props.iter().map(|one| {
            let first = given(*one).next();
            match &*one.child(Part::Expression).text() {
                "defineProps" => {
                    let types = one.child(Part::TypeArguments).children();
                    let types = types.map(|type_| self.member(type_, name, DEEP));
                    any(types.chain(first.map(|all| lists(all, name))))
                }
                // `const sum = defineModel("total")`, and `defineModel()` is the prop `modelValue`.
                "defineModel" => match first.filter(|one| one.is_quoted()) {
                    Some(one) => Some(one.text() == name),
                    None => Some(name == "modelValue"),
                },
                _ => lists(one.child(Part::Initializer), name),
            }
        });
        any(all) == Some(true)
    }

    /// Has this value a member with this name because the page itself declares it?
    fn gives(&self, of: Node, name: &str, deep: usize) -> bool {
        let Some(deep) = deep.checked_sub(1) else {
            return false;
        };
        let inside = |of: Node| self.gives(of, name, deep);
        // Behind `if (isCart(row))` it has the members of another type.
        let is_tested = || way(of).is_none_or(|way| self.tested.contains(&way));
        match of.kind() {
            Kind::PARENTHESIZED_EXPRESSION | Kind::NON_NULL_EXPRESSION => {
                inside(of.child(Part::Expression))
            }
            Kind::AS_EXPRESSION => self.is_own(of.child(Part::Type), name),
            Kind::OBJECT_LITERAL_EXPRESSION => self.creates(of, name),
            Kind::CALL_EXPRESSION => match &*of.child(Part::Expression).text() {
                "defineProps" => self.has_prop(name),
                "withDefaults" => given(of).next().is_some_and(inside),
                "toRefs" => self.is_of_vue("toRefs") && given(of).next().is_some_and(inside),
                _ => false,
            },
            Kind::PROPERTY_ACCESS_EXPRESSION if self.kind == "astro" => {
                let is_props = of.child(Part::Expression).text() == "Astro"
                    && of.child(Part::Name).text() == "props";
                is_props && !is_tested() && self.declared("Props", name, DEEP) == Some(true)
            }
            Kind::IDENTIFIER if is_tested() => false,
            Kind::IDENTIFIER if self.kind == "vue" && of.text() == "$props" => self.has_prop(name),
            Kind::IDENTIFIER => {
                let named = self.named.get(&*of.text());
                let has = |one: &Node| {
                    let type_ = one.child(Part::Type);
                    match (one.kind(), type_.is_missing()) {
                        (Kind::PARAMETER | Kind::VARIABLE_DECLARATION, false) => {
                            self.is_own(type_, name)
                        }
                        (Kind::VARIABLE_DECLARATION, true) => inside(one.child(Part::Initializer)),
                        // A parameter without a type has that of what is given to it.
                        _ => false,
                    }
                };
                self.has_variable(of)
                    && !self.others.contains(&*of.text())
                    && named.is_some_and(|all| all.iter().all(has))
            }
            _ => false,
        }
    }

    /// An object assigned directly to an untyped variable declares its own keys unless a spread or a comment can supply a type.
    fn creates(&self, object: Node, name: &str) -> bool {
        let variable = object.parent();
        variable.kind() == Kind::VARIABLE_DECLARATION
            && variable.child(Part::Name).kind() == Kind::IDENTIFIER
            && variable.child(Part::Initializer) == object
            && variable.child(Part::Type).is_missing()
            && !self.text.contains("@type")
            && !self.text.contains("@satisfies")
            && lists(object, name) == Some(true)
    }

    /// Does this object, in which the name is a key, have the type of something that the page declares?
    fn takes(&self, object: Node, name: &str) -> bool {
        let of = object.parent();
        match of.kind() {
            Kind::CALL_EXPRESSION => match &*of.child(Part::Expression).text() {
                "defineProps" => true,
                "withDefaults" => given(of).next().is_some_and(|all| {
                    let is_first = all == object;
                    !is_first && self.gives(all, name, DEEP)
                }),
                _ => false,
            },
            Kind::PROPERTY_ASSIGNMENT => is_props(of),
            Kind::VARIABLE_DECLARATION => {
                self.is_own(of.child(Part::Type), name) || self.creates(object, name)
            }
            _ => false,
        }
    }

    /// Does the page declare a variable, a function or a class for which this name can stand? What it imports does not
    /// count.
    fn has_variable(&self, name: Node) -> bool {
        let text = name.text();
        // `$total` is what the store `total` holds.
        let store = text.strip_prefix('$').filter(|_| self.kind == "svelte");
        let named = self.named.get(store.unwrap_or(&text));
        let mut scopes = named.into_iter().flatten().filter_map(|one| scope(*one));
        scopes.any(|scope| name.above().any(|outer| outer == scope))
    }

    /// Does the page import something by this name? With `export = cart` that can be a member of `cart`.
    fn is_imported(&self, name: &str) -> bool {
        let mut named = self.named.get(name).into_iter().flatten();
        named.any(|one| is_import(*one))
    }

    /// Is it a function of Vue? An app can have another one that is called the same.
    fn is_of_vue(&self, function: &str) -> bool {
        let mut named = self.named.get(function).into_iter().flatten();
        named.all(|one| {
            let mut above = one.above();
            above.any(|outer| outer.child(Part::ModuleSpecifier).text() == "vue")
        })
    }

    /// Does the page say itself that this type has a member with this name?
    fn is_own(&self, type_: Node, name: &str) -> bool {
        self.member(type_, name, DEEP) == Some(true)
    }

    /// Has a type a member with this name? Yes when the page declares it, and nothing when somebody else can have
    /// declared one, too.
    fn member(&self, type_: Node, name: &str, deep: usize) -> Option<bool> {
        let deep = deep.checked_sub(1)?;
        match type_.kind() {
            Kind::PARENTHESIZED_TYPE => self.member(type_.child(Part::Type), name, deep),
            Kind::TYPE_LITERAL => has_member(type_, name),
            // `Props & Cart` has the members of both.
            Kind::INTERSECTION_TYPE | Kind::UNION_TYPE => {
                any(type_.children().map(|one| self.member(one, name, deep)))
            }
            // `null`
            Kind::LITERAL_TYPE => type_.children().all(is_nothing).then_some(false),
            _ if is_nothing(type_) => Some(false),
            Kind::TYPE_REFERENCE => {
                let called = type_.children().next()?.text();
                if self.is_named(&called) || !SAME.contains(&&*called) {
                    return self.declared(&called, name, deep);
                }
                let mut given = type_.child(Part::TypeArguments).children();
                self.member(given.next()?, name, deep)
            }
            _ => None,
        }
    }

    /// Does something in the page have this name?
    fn is_named(&self, name: &str) -> bool {
        self.named.contains_key(name) || self.others.contains(name)
    }

    /// The same for the type that the page declares by the name `called`.
    fn declared(&self, called: &str, name: &str, deep: usize) -> Option<bool> {
        let kinds = [Kind::INTERFACE_DECLARATION, Kind::TYPE_ALIAS_DECLARATION];
        let types = self.named.get(called)?;
        let is_type = |one: &Node| {
            // Another one inside of a function would be meant only there.
            kinds.contains(&one.kind()) && one.parent().kind() == Kind::SOURCE_FILE
        };
        if self.others.contains(called) || !types.iter().all(is_type) {
            return None;
        }
        any(types.iter().map(|one| {
            if one.kind() == Kind::TYPE_ALIAS_DECLARATION {
                return self.member(one.child(Part::Type), name, deep);
            }
            // What it extends can have one, too. Then this is that one with another type.
            let bases = bases(*one).map(|base| self.member(base, name, deep));
            any(bases.chain([has_member(*one, name)]))
        }))
    }
}

/// The words with which the tags and blocks of a page declare something: `row` in `v-for="row in rows"` and in
/// `{#each rows as row}`.
pub fn given_in_tags<'t>(path: &ProjectPath, text: &'t str) -> BTreeSet<&'t str> {
    let is_svelte = path.extension() == Some("svelte");
    let mut out = BTreeSet::new();
    for part in pieces(path, text) {
        let piece = &text[part.clone()];
        if piece.starts_with('<') {
            let head = part.start..tag(text, part.start, is_svelte);
            for Attribute { name, value } in attributes(text, head, is_svelte) {
                let value = value.map_or("", |value| &text[value]);
                out.extend(words(naming(&text[name], value)));
            }
        } else if let Some(inside) = piece.strip_prefix('{').filter(|_| is_svelte) {
            out.extend(words(naming_in_block(inside)));
        }
    }
    out
}

/// The part of an attribute that has the names of what it declares: `row` in `v-for="row in rows"` and in `let:row`.
fn naming<'t>(attribute: &'t str, value: &'t str) -> &'t str {
    match attribute {
        "v-for" => {
            let mut words = outside(value, &["in", "of"]);
            &value[..words.next().map_or(value.len(), |word| word.start)]
        }
        // The parameters of its types.
        "generic" | "generics" | "slot-scope" => value,
        _ if attribute.starts_with('#') || attribute.starts_with("v-slot") => value,
        _ => match attribute.strip_prefix("let:") {
            Some(name) if value.is_empty() => name,
            Some(_) => value,
            None => "",
        },
    }
}

/// The same for what Svelte has between braces: `row` in `{#each rows as row}` and in `{:then row}`.
fn naming_in_block(inside: &str) -> &str {
    let word = word_of_svelte(inside);
    let rest = &inside[word.len()..];
    match word {
        ":then" | ":catch" => rest,
        _ => behind(word, rest).map_or("", |word| &rest[word.end..]),
    }
}

/// The words in a text, without its comments and quoted texts.
fn words(text: &str) -> impl Iterator<Item = &str> {
    let mut read = Reader { text, at: 0 };
    let tokens = std::iter::from_fn(move || Some(read.token()));
    let tokens = tokens.take_while(|token| *token != Token::End);
    tokens.filter_map(|token| match token {
        Token::Word(word) => Some(word),
        _ => None,
    })
}

/// The values about which this node can say that they are of another type: `row` in `isCart(row)`, `row.isCart()`,
/// `row instanceof Basket` and `row.constructor === Basket`. `toRefs(row)` of Vue says nothing about it.
fn tested(node: Node) -> impl Iterator<Item = Node> {
    let is_call = node.kind() == Kind::CALL_EXPRESSION
        && !["toRef", "toRefs"].contains(&&*node.child(Part::Expression).text());
    let of = match node.kind() {
        Kind::CALL_EXPRESSION => node.child(Part::Expression).child(Part::Expression),
        Kind::PROPERTY_ACCESS_EXPRESSION if is_constructor(node) => node.child(Part::Expression),
        Kind::BINARY_EXPRESSION => match node.child(Part::OperatorToken).kind() {
            Kind::INSTANCE_OF_KEYWORD => node.child(Part::Left),
            // `isCart((row = next()))`
            Kind::EQUALS_TOKEN if node.parent().kind() != Kind::EXPRESSION_STATEMENT => {
                node.child(Part::Left)
            }
            _ => node.missing(),
        },
        _ => node.missing(),
    };
    let given = given(node).filter(move |_| is_call);
    given.chain((!of.is_missing()).then_some(of))
}

/// Can this say which props a page of Vue has?
fn has_props(node: Node) -> bool {
    match node.kind() {
        Kind::CALL_EXPRESSION => {
            ["defineModel", "defineProps"].contains(&&*node.child(Part::Expression).text())
        }
        Kind::PROPERTY_ASSIGNMENT => is_props(node),
        _ => false,
    }
}

/// Where a variable, a parameter, a function or a class holds that has its name here. Nothing for what has it elsewhere, and
/// for a type.
fn scope(named: Node) -> Option<Node> {
    let mut of = named;
    // `const { sum: [total] } = cart`
    while of.kind() == Kind::BINDING_ELEMENT {
        of = of.parent().parent();
    }
    let is_alone = of.parent().kind() != Kind::VARIABLE_DECLARATION_LIST;
    match of.kind() {
        Kind::PARAMETER => Some(of.parent()),
        // `catch (total) {}`
        Kind::VARIABLE_DECLARATION if is_alone => Some(of.parent()),
        Kind::VARIABLE_DECLARATION
        | Kind::FUNCTION_DECLARATION
        | Kind::CLASS_DECLARATION
        | Kind::ENUM_DECLARATION => of.above().find(|one| BLOCKS.contains(&one.kind())),
        _ => None,
    }
}

/// What a call gives to its function.
fn given(call: Node) -> impl Iterator<Item = Node> {
    call.child(Part::Arguments).children()
}

/// Is it `props: { total: Number }` in the object that a page of Vue exports as its component?
fn is_props(entry: Node) -> bool {
    is_option(entry, "props")
}

/// Is it the entry with this name in that object, or in the one that `defineOptions` gets?
pub fn is_option(entry: Node, name: &str) -> bool {
    let object = entry.parent();
    let call = object.parent();
    // `export default defineComponent({ … })`. Behind a function an object says less than its parameters do.
    let is_given = call.kind() == Kind::CALL_EXPRESSION && given(call).next() == Some(object);
    let of = if is_given { call.parent() } else { call };
    let is_own = of.kind() == Kind::EXPORT_ASSIGNMENT
        || is_given && call.child(Part::Expression).text() == "defineOptions";
    is_own && entry.child(Part::Name).text() == name
}

/// Does the script of a page of Vue say itself all that its component has? Others say more with `mixins: [shared]`, with
/// `extends: Base` and with `export default mixins(Shared).extend({ … })`, and a class has what it extends.
pub fn is_whole(script: Node) -> bool {
    let is_base = |one: Node| {
        ["extends", "mixins"]
            .iter()
            .any(|name| is_option(one, name))
    };
    let mut statements = script.children();
    !script.below().any(is_base)
        && statements.all(|one| {
            let mut words = one.child(Part::Modifiers).children();
            let value = one.child(Part::Expression);
            match one.kind() {
                Kind::EXPORT_ASSIGNMENT if value.kind() == Kind::CALL_EXPRESSION => {
                    let maker = value.child(Part::Expression);
                    let is_vue = maker.child(Part::Expression).text() == "Vue";
                    let object = given(value).next();
                    (is_vue || MAKERS.contains(&&*maker.text()))
                        && object.is_none_or(|object| !object.children().any(is_spread))
                }
                Kind::EXPORT_ASSIGNMENT => {
                    value.kind() == Kind::OBJECT_LITERAL_EXPRESSION
                        && !value.children().any(is_spread)
                }
                _ => !words.any(|word| word.kind() == Kind::DEFAULT_KEYWORD),
            }
        })
}

/// These give back the component that they get.
const MAKERS: [&str; 2] = ["defineComponent", "defineNuxtComponent"];

/// Does the script that Svelte runs for each component have `export let total`?
fn exports(path: &ProjectPath, text: &str, prop: &str) -> bool {
    let mut scripts = scripts(path, text).filter_map(|part| {
        let begin = tag(text, part.start, true);
        let mut words = attributes(text, part.start..begin, true).map(|one| &text[one.name]);
        // What the script for all of them exports is no prop.
        let is_shared = words.any(|word| ["context", "module"].contains(&word));
        (!is_shared).then_some(Reader {
            text: &text[..part.end],
            at: begin,
        })
    });
    scripts.any(|mut read| {
        let mut before = [Token::End; 2];
        loop {
            let token = read.token();
            if token == Token::End {
                return false;
            }
            if before == [Token::Word("export"), Token::Word("let")] && token == Token::Word(prop) {
                return true;
            }
            before = [before[1], token];
        }
    })
}

/// Is this one of the props in `{ total: Number }` or `["total"]`? With `...others` nobody knows which of them counts.
fn lists(props: Node, name: &str) -> Option<bool> {
    let entries = props.children();
    // Nobody can read `[key]: Number` and `[key]`.
    let names: Vec<_> = match props.kind() {
        Kind::AS_EXPRESSION => return lists(props.child(Part::Expression), name),
        _ if props.children().any(is_spread) => return None,
        Kind::ARRAY_LITERAL_EXPRESSION => entries
            .map(|one| one.is_quoted().then(|| one.text()))
            .collect(),
        Kind::OBJECT_LITERAL_EXPRESSION => entries
            .map(|one| Some(one.child(Part::Name).text()).filter(|key| !key.is_empty()))
            .collect(),
        _ => return None,
    };
    let has = names.iter().flatten().any(|one| one == name);
    (has || names.iter().all(Option::is_some)).then_some(has)
}

fn is_spread(one: Node) -> bool {
    [Kind::SPREAD_ASSIGNMENT, Kind::SPREAD_ELEMENT].contains(&one.kind())
}

/// Is it `null` or `undefined`, which have no members?
fn is_nothing(type_: Node) -> bool {
    [Kind::NULL_KEYWORD, Kind::UNDEFINED_KEYWORD].contains(&type_.kind())
}

/// Has one of these types the member? Nothing when one of them can have it from elsewhere.
fn any(mut types: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    types.try_fold(false, |found, one| Some(one? || found))
}

/// What an interface or a class extends or implements.
pub fn bases(of: Node) -> impl Iterator<Item = Node> {
    let clauses = of.children();
    let clauses = clauses.filter(|one| one.kind() == Kind::HERITAGE_CLAUSE);
    clauses.flat_map(Node::children)
}

/// Does what stands between these braces have a member with this name? With `[name: string]: number` nobody can say no.
fn has_member(braces: Node, name: &str) -> Option<bool> {
    let is_it = |one: Node| {
        let signatures = [
            Kind::GET_ACCESSOR,
            Kind::METHOD_SIGNATURE,
            Kind::PROPERTY_SIGNATURE,
            Kind::SET_ACCESSOR,
        ];
        signatures.contains(&one.kind()) && one.child(Part::Name).text() == name
    };
    let has = braces.children().any(is_it);
    let is_open = |one: Node| one.kind() == Kind::INDEX_SIGNATURE;
    (has || !braces.children().any(is_open)).then_some(has)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use oma_code_core::SourceText;

    use super::super::{Reach, modules, places};
    use super::*;
    use crate::testing::tree;

    /// Of which places with `total` does a page say itself what stands there? They have a `°` in front.
    #[track_caller]
    fn check(path: &str, marked: &str) {
        let text = marked.replace('°', "");
        let (path, source) = (ProjectPath::new(path).unwrap(), SourceText::new(&text));
        let names = places(&path, &text, &BTreeSet::from(["total"]));
        let reach = Reach {
            elements: false,
            by_value: true,
            everyone: false,
        };
        let read = modules(&path, &source, &names, reach).unwrap().modules;
        let trees = read
            .iter()
            .map(|one| tree(one.path.as_str(), &one.text))
            .collect::<Vec<_>>();
        let mut found = BTreeSet::new();
        for (module, tree) in read.iter().zip(&trees) {
            let tags = Tags::new(&path, &text, reach);
            let page = Declared::new(&path, &text, tags, &BTreeSet::new(), &trees[0], tree);
            let places = module.places.iter();
            let places = places.map(|place| (source.from_utf16(place.start), place.end));
            found.extend(
                places
                    .filter(|(at, end)| page.has(*at, *end))
                    .map(|(at, _)| at),
            );
        }
        let mut shown = text.clone();
        for at in found.iter().rev() {
            shown.insert(*at, '°');
        }
        assert_eq!(shown, marked);
    }

    /// A page of Vue with this script and this template.
    #[track_caller]
    fn vue(script: &str, template: &str) {
        let text = format!(
            "<script setup lang=\"ts\">\n{script}\n</script>\n<template>{template}</template>"
        );
        check("cart.vue", &text);
    }

    #[test]
    fn props_of_vue() {
        let template = "<p :title=\"°total\" v-if=\"°total > 1\">{{ °total }} {{ cart.total }}</p>";
        for script in [
            "defineProps<{ °total?: number }>()",
            "interface Props { °total: number }\nconst props = defineProps<Props>(), sum = props.°total;",
            "type Props = Readonly<{ °total: number }>\ndefineProps<Partial<Props>>()",
            "interface Row { °total: number }\ntype Props = Row & { name: string }\ndefineProps<Props>()",
            "interface Row { °total?: number }\ninterface Props extends Row { °total: number }\ndefineProps<Props>()",
            "interface Row { °total: number }\ninterface Props extends Partial<Row> { name: string }\ndefineProps<Props>()",
            "withDefaults(defineProps<{ °total?: number }>(), { °total: 1 })",
            "const { °total, cart: { total: sum } } = defineProps<{ °total: number; cart: Cart }>()",
            "const { °total: sum } = toRefs(defineProps<{ °total: number }>())",
            "import { toRefs } from \"vue\"\nconst props = defineProps<{ °total: number }>()\n\
             const { °total: sum } = toRefs(props), other = props.°total",
            "defineProps({ °total: Number, cart: { type: Object } })",
            "defineProps([\"total\"])",
            "const sum = defineModel<number>(\"total\")",
            "const sum = defineModel<number>(\"total\")\ndefineProps<{ name: string }>()",
            "defineProps({ °total: Number, [name]: String })",
        ] {
            vue(script, template);
        }
        for script in [
            "defineProps<Props>()",
            "defineProps<{ name: string }>()",
            "interface Props extends Cart {}\ndefineProps<Props>()",
            // This is the member of the other type, only with another type.
            "interface Props extends Cart { total: number }\ndefineProps<Props>()",
            "interface Props { total: number }\ninterface Props extends Cart {}\ndefineProps<Props>()",
            "interface Row extends Cart { name: string }\ninterface Props extends Row { total: number }\ndefineProps<Props>()",
            "type Row = Cart & { name: string }\ninterface Props extends Row { total: number }\ndefineProps<Props>()",
            "interface Props extends Omit<Cart, \"sum\"> { total: number }\ndefineProps<Props>()",
            "type Props = { °total: number } & Cart\ndefineProps<Props>()",
            "type Props = { [name: string]: number }\ndefineProps<Props & { °total: number }>()",
            "type Props = Props\ndefineProps<Props>()",
            "defineProps({ ...all })",
            "defineProps({ [name]: Number })",
            "defineProps([name])",
            "defineProps(all)",
            // The type can have it as well.
            "const sum = defineModel<number>(\"total\")\nconst props = defineProps<Cart>()\nprops.total;",
            "interface Row { °total: number }",
        ] {
            vue(script, &template.replace('°', ""));
        }
    }

    #[test]
    fn variables() {
        for (script, template) in [
            ("const °total = 1;", "{{ °total }}"),
            ("const { total } = useCart();", "{{ °total }}"),
            ("const { sum: [°total] } = useCart();", "{{ °total }}"),
            // Somewhere else it is not this one.
            ("const sum = (°total: number) => °total + 1;", "{{ total }}"),
            ("try { go() } catch (°total) { log(°total) }", "{{ total }}"),
            ("for (const °total of all) log(°total);", "{{ total }}"),
            // With `export = cart` it is a member of `cart`.
            ("import { total } from \"./cart\";", "{{ total }}"),
            (
                "import { total } from \"./cart\"; defineProps<{ °total: 1 }>();",
                "{{ total }}",
            ),
            ("", "{{ total }} {{ $props.total }}"),
        ] {
            vue(script, template);
        }
        // Its name stands for a prop of the component, too.
        vue(
            "const °total = 1;",
            "<Cart :total :sum=\"°total\" /><total />",
        );
        // A mistake can have swallowed a declaration.
        vue("const total = 1; const = {", "{{ total }}");
    }

    #[test]
    fn values_with_a_type_of_the_page() {
        for script in [
            "const row: { °total: number } = { °total: 1 }; row.°total;",
            "interface Row { °total: number }\nconst show = (row: Row | null | undefined) => row!.°total;",
            "interface Row { °total: number }\nconst show = (row: Row | Cart) => row.total;",
            "interface Row { °total: number }\nconst show = ({ °total }: Row) => °total;",
            "const sum = (row as { °total: number }).°total;",
            "const row = all[0]; row.total;",
            "const show = (row: Cart) => row.total;",
            "const row: Cart = { total: 1 };",
            "const row = { °total: 1 }; row.°total;",
            "const row = { total: 1, ...extras }; row.total;",
            "const row = { ...extras, total: 1 }; row.total;",
            "const row = { total: 1 } satisfies Cart; row.total;",
            "const row = { °total: 1 }; if (isCart(row)) row.total;",
            "class Row { °total = 1 }",
            "function show() { interface Row { °total: number } }",
            "const °total = 1; const row: { °total: number } = { °total };",
            "import { total } from \"./cart\"; const row: { °total: number } = { total };",
            "import { toRefs } from \"./refs\"; const { total } = toRefs(row as { °total: number });",
            // It adds to a type that everybody has.
            "declare global { interface Cart { total: number } }",
            // These are the member of another type, too.
            "class Row implements Cart { total = 1 }",
            "class Row extends Basket { get total() { return super.total; } }",
            "interface Row extends Cart { total: 1 }\nconst show = (row: Row) => row.total;",
        ] {
            vue(script, "");
        }
    }

    /// The type and the variable of the page, with something else in it that can have the same name.
    #[track_caller]
    fn beside(script: &str, template: &str) {
        let own = "interface Row { °total: number }\nconst row: Row = { °total: 1 };";
        vue(&format!("{own}\n{script}"), template);
    }

    #[test]
    fn another_variable_with_the_same_name() {
        beside(
            "const show = (row: Row) => row.°total;",
            "{{ row.°total }} <p v-for=\"one in all\">{{ row.°total }}</p>",
        );
        for script in [
            "const show = (row: Cart) => row.total;",
            "const show = (row: Cart) => { const { total } = row; };",
            "const show = ({ cart: row }: Shop) => row.total;",
            "function show() { const row = load(); return row.total; }",
            "for (const row of carts) row.total;",
            "carts.map((row) => row.total);",
            "{ var row: Cart = load(); } row.total;",
        ] {
            beside(script, "{{ row.total }}");
        }
        for tag in [
            "v-for=\"row in carts\"",
            "v-for=\"({ row }, index) of carts\"",
            "v-slot=\"row\"",
            "#item=\"{ row }\"",
            "slot-scope=\"row\"",
        ] {
            beside("", &format!("<Cart {tag}>{{{{ row.total }}}}</Cart>"));
        }
        beside("", "<Cart @pick=\"(row: Cart) => row.total\" />");
        vue(
            "const props = defineProps<{ °total: number }>(); props.total;",
            "<p v-for=\"props in carts\">{{ props.total }} {{ °total }}</p>",
        );
    }

    #[test]
    fn another_type_with_the_same_name() {
        for script in [
            "function show<Row extends Cart>(row: Row) { return row.total; }",
            "function show() { interface Row extends Cart {} const one = load() as Row; one.total; }",
            "function show() { type Row = Cart; const one: Row = load(); one.total; }",
            "type Of<T> = T extends infer Row ? Row : 0; let one: Of<Cart>; one.total;",
            "declare global { interface Row { sum: number } } const one: Row = load(); one.total;",
            "class Row {} const one: Row = load(); one.total;",
        ] {
            let own = "interface Row { °total: number }";
            vue(&format!("{own}\n{script}"), "");
        }
        // Not that of the language.
        vue(
            "type Partial<T> = T & Cart; const row: Partial<{ °total: 1 }> = load(); row.total;",
            "",
        );
        check(
            "cart.vue",
            "<script lang=\"ts\">interface Row { °total: number }</script>\
             <script setup lang=\"ts\" generic=\"Row extends Cart\">\
             const row: Row = load(); row.total;</script>",
        );
    }

    #[test]
    fn values_that_something_is_asked_about() {
        for script in [
            "if (isCart(row)) row.total;",
            "row instanceof Basket ? row.total : 0;",
            "if (row.constructor === Basket) row.total;",
            "row.isCart() && row.total;",
            "check(row!); row.total;",
            "isCart((row = load())) && row.total;",
        ] {
            beside(script, "");
        }
        beside("", "<p v-if=\"isCart(row)\">{{ row.total }}</p>");
        // This says something about a part of it.
        beside(
            "show(row.°total); row.°total;",
            "<p v-if=\"isCart(row.cart)\">{{ row.°total }}</p>",
        );
        check(
            "cart.astro",
            "---\ninterface Props { °total: number }\n---\n{isCart(Astro.props) && Astro.props.total}",
        );
    }

    #[test]
    fn pages_of_vue_without_setup() {
        let template = "<template>{{ °total }}</template>";
        for script in [
            "export default { props: { °total: Number } };",
            "export default defineComponent({ props: [\"total\"], data: () => ({ total: 1 }) });",
        ] {
            check(
                "cart.vue",
                &format!("<script>\n{script}\n</script>\n{template}"),
            );
        }
        let template = template.replace('°', "");
        for script in [
            "const °total = 1;",
            "export default { data: () => ({ total: 1 }) };",
            "export default { computed: { props: { total: 1 } } };",
        ] {
            check(
                "cart.vue",
                &format!("<script>\n{script}\n</script>\n{template}"),
            );
        }
    }

    #[test]
    fn other_pages() {
        for (path, text) in [
            (
                "cart.svelte",
                "<script lang=\"ts\">let { °total }: { °total: number } = $props();</script>\
                 {°total}<Row {total} sum={°total} {...°total} />",
            ),
            (
                "cart.svelte",
                "<script lang=\"ts\">let { total }: Props = $props();</script>{°total}",
            ),
            (
                "cart.svelte",
                "<script>export let °total; const sum = 1;</script>{°total}{°$total}{sum}",
            ),
            (
                "cart.svelte",
                "<script>const °total = writable(1);</script>{°$total}",
            ),
            (
                "cart.svelte",
                "{#each carts as { total }}{total}{/each}{#snippet row({ total })}{total}{/snippet}",
            ),
            (
                "cart.astro",
                "---\ninterface Props { °total: number }\nconst { °total } = Astro.props;\n\
                 const sum = Astro.props.°total;\n---\n<p>{°total}</p><Row total={°total} />",
            ),
            (
                "cart.astro",
                "---\nconst { total } = Astro.props;\n---\n<p>{°total}</p>",
            ),
            (
                "cart.svelte",
                "<script lang=\"ts\">interface Row extends Cart { total: 1 }\
                 let { total }: Row = $props();</script>{°total}",
            ),
            (
                "cart.astro",
                "---\ninterface Props extends Cart { total: number }\nconst { total } = Astro.props;\n\
                 const sum = Astro.props.total;\n---\n<p>{°total}</p>",
            ),
            (
                "cart.mdx",
                "export const °total = 1\n\n{°total} {props.total}\n",
            ),
        ] {
            check(path, text);
        }
    }

    /// Does this component say itself that it has the prop?
    #[track_caller]
    fn declares(path: &str, text: &str, prop: &str) -> bool {
        let (path, source) = (ProjectPath::new(path).unwrap(), SourceText::new(text));
        let reach = Reach {
            elements: false,
            by_value: true,
            everyone: false,
        };
        let names = BTreeMap::new();
        let read = modules(&path, &source, &names, reach).unwrap();
        let script = &read.modules[0];
        let script = tree(script.path.as_str(), &script.text);
        let page = Declared::of(&path, text, &script, &script);
        page.declares(prop)
    }

    #[test]
    fn props_that_a_component_of_vue_declares() {
        for script in [
            "defineProps<{ total: number }>();",
            "interface Row { total?: number } interface Props extends Row { a: 1 } defineProps<Props>();",
            "withDefaults(defineProps<{ total?: number }>(), { total: 1 });",
            "defineProps([\"total\"]);",
            "const a = defineModel<number>(\"total\"); defineProps<{ a: 1 }>();",
        ] {
            let text = format!("<script setup lang=\"ts\">{script}</script>");
            assert!(declares("Row.vue", &text, "total"), "{script}");
            assert!(!declares("Row.vue", &text, "sum"), "{script}");
        }
        for script in [
            "defineProps<Cart>();",
            "defineProps<Cart & { total: number }>();",
            "const a = defineModel<number>(\"total\"); defineProps<Cart>();",
            "interface Props extends Cart { total: number } defineProps<Props>();",
            "defineProps({ ...all, total: Number });",
            "defineProps<{ total: number }>(); defineOptions({ mixins: [shared] });",
            "const total = 1;",
            "defineProps<{ total: number }>(); const = {",
        ] {
            let text = format!("<script setup lang=\"ts\">{script}</script>");
            assert!(!declares("Row.vue", &text, "total"), "{script}");
        }
        for (script, expected) in [
            ("export default { props: { total: Number } };", true),
            (
                "export default defineComponent({ props: [\"total\"] });",
                true,
            ),
            (
                "export default Vue.extend({ props: { total: Number } });",
                true,
            ),
            (
                "export default { props: { total: Number }, mixins: [shared] };",
                false,
            ),
            (
                "export default defineComponent({ extends: Base, props: { total: Number } });",
                false,
            ),
            (
                "export default mixins(shared).extend({ props: { total: Number } });",
                false,
            ),
            (
                "export default { props: { total: Number }, ...shared };",
                false,
            ),
            (
                "export default defineComponent((props: Cart) => () => 1, { props: [\"total\"] });",
                false,
            ),
            ("const row = { props: { total: Number } };", false),
        ] {
            let text = format!("<script lang=\"ts\">{script}</script>");
            assert_eq!(declares("Row.vue", &text, "total"), expected, "{script}");
        }
        let model = "<script setup>const a = defineModel();</script>";
        assert!(declares("Row.vue", model, "modelValue"));
        assert!(!declares("Row.vue", model, "total"));
    }

    #[test]
    fn props_that_other_components_declare() {
        for (path, text, expected) in [
            (
                "a.svelte",
                "<script lang=\"ts\">let { total }: { total: number } = $props();</script>",
                true,
            ),
            (
                "a.svelte",
                "<script>let { total: sum = 1, ...rest } = $props();</script>",
                true,
            ),
            ("a.svelte", "<script>export let total = 1;</script>", true),
            (
                "a.svelte",
                "<script lang=\"ts\">interface Props { total: 1 } let props: Props = $props();</script>",
                true,
            ),
            (
                "a.svelte",
                "<script>let { ...total } = $props();</script>",
                false,
            ),
            (
                "a.svelte",
                "<script>let { sum: total } = $props();</script>",
                false,
            ),
            (
                "a.svelte",
                "<script lang=\"ts\">let { total }: Cart = $props();</script>",
                false,
            ),
            (
                "a.svelte",
                "<script lang=\"ts\">interface $$Props extends Cart {} export let total;</script>",
                false,
            ),
            (
                "a.svelte",
                "<script>/** @type {import('./cart').Cart} */ let { total } = $props();</script>",
                false,
            ),
            (
                "a.svelte",
                "<script context=\"module\">export let total = 1;</script>",
                false,
            ),
            (
                "a.svelte",
                "<script module>export let total = 1;</script>",
                false,
            ),
            ("a.svelte", "<script>let total = 1;</script>", false),
            (
                "a.astro",
                "---\ninterface Props { total: number }\n---\n<p>1</p>",
                true,
            ),
            (
                "a.astro",
                "---\ntype Props = Omit<{ total: number }, \"a\">;\n---\n<p>1</p>",
                true,
            ),
            (
                "a.astro",
                "---\ntype Props = Cart;\nconst { total } = Astro.props;\n---\n<p>1</p>",
                false,
            ),
            (
                "a.astro",
                "---\nconst { total } = Astro.props;\n---\n<p>1</p>",
                false,
            ),
            ("a.mdx", "export const total = 1\n\n{props.total}\n", false),
        ] {
            assert_eq!(declares(path, text, "total"), expected, "{text}");
        }
    }

    #[test]
    fn what_a_template_declares() {
        for block in [
            "{#each carts as row}{row.total}{/each}",
            "{#each carts as { row }, index (row)}{row.total}{/each}",
            "{#await load() then row}{row.total}{/await}",
            "{#await load()}{:then row}{row.total}{/await}",
            "{#await load()}{:catch row}{row.total}{/await}",
            "{#snippet show(row: Cart)}{row.total}{/snippet}",
            "{#each carts as one}{@const row = one}{row.total}{/each}",
            "<List let:row>{row.total}</List>",
            "<List let:one={row}>{row.total}</List>",
        ] {
            let own = "interface Row { °total: number }\nconst row: Row = { °total: 1 };";
            check(
                "cart.svelte",
                &format!("<script lang=\"ts\">{own}</script>{block}"),
            );
        }
        let own = "interface Row { °total: number }\nconst row: Row = { °total: 1 };";
        for (script, block) in [
            ("", "{#each all as one}{row.°total}{/each}"),
            ("", "{carts.map((one) => <p>{row.°total}</p>)}"),
        ] {
            let kind = if block.contains('#') {
                "svelte"
            } else {
                "astro"
            };
            let text = match kind {
                "svelte" => format!("<script lang=\"ts\">{own}{script}</script>{block}"),
                _ => format!("---\n{own}{script}\n---\n{block}"),
            };
            check(&format!("cart.{kind}"), &text);
        }
        check(
            "cart.astro",
            &format!("---\n{own}\n---\n{{carts.map((row) => <p>{{row.total}}</p>)}}"),
        );
    }
}
