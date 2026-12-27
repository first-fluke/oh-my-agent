//! What a verdict is worth in the script of a file like `cart.vue`.
//!
//! The compiler reads the scripts of such a file as a module, see `mixed/module.rs` and `mixed/page.rs`, and there it is
//! right about what the script says itself. Typed scripts also get declarations for the names a framework supplies,
//! see `mixed/declared.rs`. A few cases can look certain even when the framework would choose another declaration.

use oma_code_core::ProjectPath;

use super::{Judge, Verdict};
use crate::class::is_class;
use crate::doubt::is_function;
use crate::pinned::{Kind, Part};
use crate::program::Reply;
use crate::role::Role;
use crate::tree::{Node, Tree};

const FOREIGN: Verdict =
    Verdict::Undecided("only the compiler of the framework understands this file");

impl Judge<'_> {
    /// `verdict` is what the compiler says about the place that ends here.
    pub(super) fn in_page(&self, path: &ProjectPath, end: u32, verdict: Verdict) -> Reply<Verdict> {
        let Some(scripts) = self.names.pages.get(path) else {
            return Ok(verdict);
        };
        // A generated expression can prove a use. A missing render binding can still be supplied by a component.
        if !scripts.iter().any(|part| part.contains(&(end - 1)))
            && (verdict != Verdict::Use || self.checker.file(path)?.tree.has_mistake_in(0..end))
        {
            return Ok(FOREIGN);
        }
        let is_use = match verdict {
            Verdict::Use => true,
            Verdict::Other | Verdict::Undeclared(_) | Verdict::Unsaid(_) => false,
            _ => return Ok(verdict),
        };
        let file = self.checker.file(path)?;
        let name = file.tree.name_at(end);
        let is_foreign = if is_use {
            // A named import of a CommonJS class can refer to a static property without naming that member.
            let common =
                self.subject.is_member && crate::graph::is_script(self.subject.file.as_str());
            let reactive = path.extension() == Some("svelte")
                && self.names.for_everyone
                && is_reactive(&file.tree, &name.text());
            common || reactive || path.extension() == Some("svelte") && inferred_rune(name)
        } else {
            // A script begins with a new statement, whatever the compiler could not read in front of it. Behind a mistake
            // the tree can lack what stands there, or have it as something else.
            let mut scripts = scripts.iter().filter(|script| script.contains(&(end - 1)));
            let begin = scripts.next().map_or(0, |script| script.start);
            file.tree.has_mistake_in(begin..end)
                || path.extension() == Some("vue") && has_this(name)
        };
        Ok(if is_foreign { FOREIGN } else { verdict })
    }
}

/// Does the outermost function around a name say something about `this`, and not in a class? In the object that a script
/// of Vue exports it is the component, and nothing in the file says that. `const self = this` can stand anywhere in it.
fn has_this(name: Node) -> bool {
    let mut around = name.above().filter(|one| is_function(*one));
    let function = around.by_ref().last();
    let mut words = function.into_iter().flat_map(Node::below);
    words.any(|one| one.kind() == Kind::THIS_KEYWORD && !one.above().any(is_class))
}

/// Does a statement like `$: total = cart.total` declare this name in Svelte? Nothing else has to, so what holds for
/// everyone is not what it means.
fn is_reactive(tree: &Tree, name: &str) -> bool {
    let is_it = |one: Node| one.is_word() && one.text() == name;
    tree.root().children().any(|one| {
        let mut inside = one.below();
        let set = inside.find(|one| one.kind() == Kind::BINARY_EXPRESSION);
        let target = set.map(|set| set.child(Part::Left));
        one.child(Part::Label).text() == "$"
            && target.is_some_and(|all| is_it(all) || all.below().any(is_it))
    })
}

/// The type of a variable receiving a rune does not declare the keys in its untyped argument.
fn inferred_rune(name: Node) -> bool {
    let Role::Key(object) = Role::of(name) else {
        return false;
    };
    object.above().any(|call| {
        if call.kind() != Kind::CALL_EXPRESSION || !call.child(Part::TypeArguments).is_missing() {
            return false;
        }
        let called = call.child(Part::Expression);
        let state = called.kind() == Kind::PROPERTY_ACCESS_EXPRESSION
            && called.child(Part::Expression).text() == "$state"
            && called.child(Part::Name).text() == "raw";
        state || matches!(&*called.text(), "$state" | "$bindable")
    })
}
