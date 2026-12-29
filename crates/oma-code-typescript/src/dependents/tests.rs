use super::*;
use crate::TypeScript;
use oma_code_core::dependents::Difference;
use oma_code_core::{Engine, SourceText, testing::Project};
use std::sync::Arc;

fn reached(was: &str, now: Option<&str>, others: &[(&str, &str)]) -> Vec<String> {
    let project = Project::new(others);
    if let Some(text) = now {
        project.write("cart.tsx", text);
    }
    let change = Change {
        path: ProjectPath::new("cart.tsx").unwrap(),
        before: Before::Text(Arc::new(SourceText::new(was))),
    };
    let result = TypeScript
        .dependents(&project.context(), &[change])
        .unwrap();
    let Found::Complete(files) = result else {
        panic!("{result:?}")
    };
    files
        .into_items()
        .into_iter()
        .map(|file| file.to_string())
        .collect()
}

fn differs(was: &str, now: &str) -> bool {
    let path = ProjectPath::new("cart.tsx").unwrap();
    let read = |text| surface::read(&path, text).unwrap();
    !Difference::new(Some(&read(was)), Some(&read(now))).is_nothing()
}

#[test]
fn a_body_only_counts_when_the_result_depends_on_it() {
    for source in [
        "export function get(): number { return old }",
        "export const Page = () => <div>{old}</div>",
        "export function get() { log(old); return 3 }",
        "export function log() { console.log(old) }",
        "export class Cart { get(): number { return old } }",
        "export class Cart extends Base implements Old, Shop.Cart<old> { get(): number { return old } }",
        "export function get() { const f = () => old; return <div/> }",
        "const hidden = old; export const total = 1",
    ] {
        assert!(
            !differs(source, &source.replace("old", "other")),
            "{source}"
        );
    }
    for source in [
        "export function get() { return old }",
        "export const get = () => old",
        "export function get() { const x = old; return x }",
        "export function get(x: old): number { return 0 }",
        "export interface Cart { total: old }",
        "type Inner = old; export function get(): Inner { return old }",
        "export class Cart { get() {return old} }",
    ] {
        assert!(differs(source, &source.replace("old", "other")), "{source}");
    }
}

#[test]
fn only_a_use_counts_unless_the_name_disappears() {
    let files = [
        ("page.ts", "import {total as n} from './cart'; n()"),
        ("only.ts", "import {total} from './cart'"),
        ("other.ts", "import {count} from './cart'; count()"),
    ];
    let old = "export const total = () => 0; export const count = () => 0";
    let now = "export const total = (x: number) => x; export const count = () => 0";
    assert_eq!(reached(old, Some(now), &files), ["page.ts"]);
    assert_eq!(
        reached(old, Some("export const count = () => 0"), &files),
        ["only.ts", "page.ts"]
    );
}

#[test]
fn a_type_travels_through_an_alias_a_result_and_a_star() {
    let files = [
        (
            "make.ts",
            "import {Cart as C} from './cart'; export declare function make(): C",
        ),
        ("index.ts", "export * from './make'"),
        (
            "page.ts",
            "import * as shop from './index'; shop.make().total",
        ),
        ("other.ts", "import * as shop from './index'; shop.other()"),
    ];
    let old = "export interface Cart { total: number }";
    assert_eq!(
        reached(old, Some("export interface Cart { total: string }"), &files),
        ["make.ts", "page.ts"]
    );
}

/// Such a class can be wrong itself. But its users only have a change of what stands in the class.
#[test]
fn a_change_goes_through_a_class_that_implements_something() {
    let files = [
        (
            "list.ts",
            "import {Cart} from './cart'; export declare class List implements Page<Cart> { first(): Cart }",
        ),
        (
            "sum.ts",
            "import {List} from './list'; new List().first().total",
        ),
        (
            "row.ts",
            "import {Cart} from './cart'; export class Row implements Cart { total = 1 }",
        ),
        ("page.ts", "import {Row} from './row'; new Row().total"),
    ];
    let old = "export interface Cart { total: number }";
    assert_eq!(
        reached(old, Some("export interface Cart { total: string }"), &files),
        ["row.ts", "list.ts", "sum.ts"]
    );
}

#[test]
fn a_default_can_be_named_or_loaded() {
    let files = [
        ("a.ts", "import get from './cart'; get()"),
        ("b.ts", "import * as c from './cart'; c.default()"),
        ("c.ts", "import('./cart').then(c => c.default())"),
        ("d.ts", "export * from './cart'"),
        ("e.ts", "import get from './d'; get()"),
    ];
    assert_eq!(
        reached(
            "export default () => 1",
            Some("export default () => 'a'"),
            &files
        ),
        ["b.ts", "c.ts", "a.ts"]
    );
}

#[test]
fn a_deleted_file_reaches_even_empty_imports() {
    let files = [
        ("a.ts", "import './cart'"),
        ("b.ts", "import {} from './cart'"),
        ("c.ts", "export {} from './cart'"),
        ("d.ts", "export * from './cart'"),
    ];
    assert_eq!(
        reached("export const n = 1", None, &files),
        ["a.ts", "b.ts", "c.ts", "d.ts"]
    );
}

#[test]
fn forwarding_only_a_type_changes_an_export() {
    let was = "export { X } from './x'";
    assert!(differs(was, "export type { X } from './x'"));
    assert!(differs(was, "export { type X } from './x'"));
}

#[test]
fn an_edit_inside_a_component_stops_before_listing_the_project() {
    let project = Project::new(&[(
        "cart.tsx",
        "export function Cart() { log(); return <div/> }",
    )]);
    let context = project.context();
    let change = Change {
        path: ProjectPath::new("cart.tsx").unwrap(),
        before: Before::Text(Arc::new(SourceText::new(
            "export function Cart() { return <div/> }",
        ))),
    };
    let result = TypeScript.dependents(&context, &[change]).unwrap();
    let Found::Complete(files) = result else {
        panic!("{result:?}")
    };
    assert!(files.into_items().is_empty());
    assert!(!context.is_listed());
}

#[test]
fn the_implementation_of_an_overload_is_hidden() {
    let old = "export function f(x: number): number; export function f(x: any) { return data(x) }";
    assert!(!differs(old, &old.replace("data", "other")));
    assert!(differs(old, &old.replace("number", "string")));
}

#[test]
fn checked_javascript_can_use_a_changed_type() {
    let files = [
        (
            "checked.js",
            "// @ts-check\nimport {total} from './cart'; total()",
        ),
        ("plain.js", "import {total} from './cart'; total()"),
    ];
    assert_eq!(
        reached(
            "export function total() {}",
            Some("export function total(n: number) {}"),
            &files
        ),
        ["checked.js"]
    );
}

#[test]
fn a_reexport_can_change_its_source() {
    let files = [
        ("a.ts", "export const n = 1"),
        ("b.ts", "export const n = 'two'"),
        ("page.ts", "import {n} from './cart'; n.toFixed()"),
    ];
    assert_eq!(
        reached(
            "export {n} from './a'",
            Some("export {n} from './b'"),
            &files
        ),
        ["page.ts"]
    );
}
