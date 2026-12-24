# oma-code

One small program that answers questions about code: where a symbol is used, where it is declared, what
the compiler says about a file, which lines contain a text. It answers for TypeScript, JavaScript, Python
and Dart, and searches text in every file. A question starts what it needs and ends it again: there is no
daemon, no index, no cache on disk and no file watcher.

It is being built and nothing in OMA uses it yet.

| Crate | Content |
|---|---|
| `oma-code` | The program: one question on the command line, or many over MCP |
| `oma-code-core` | Questions and answers, files, text search, import graph, limits, started programs |
| `oma-code-syntax` | Outline, find and body of declarations, from a parser |
| `oma-code-typescript` | References, definitions and diagnostics with the compiler of TypeScript 7 |
| `oma-code-python` | The same with `ty` |
| `oma-code-dart` | The same with a resolver of our own, and diagnostics with the project's SDK |

## Rules

1. An answer is complete, or it says that it is not and names file, line and reason. An empty answer needs
   the same proof. Nothing is left out in silence.
2. Every started program ends with its question, also when the caller is killed. Memory and time are
   limited; reaching a limit is a refusal with that reason.
3. Files are read as they are on disk now. Lines and columns count from 1, a column is one character.
   Paths are relative to the root of the project, with `/` on every system.
4. Nothing is written into the project, and no question needs the network.

## A language

A language fills the trait `Engine` with `references`, `definition` and `diagnostics`. It gets a `Context`,
which reads files (`read`: once for a question, so every step sees the same text), starts programs
(`start`: they end with the question) and knows the limits (`check`). It returns an `Answer`:

```rust
match engine.references(&context, &symbol) {
    Ok(Found::Complete(all)) => …    // `all.items()` is everything there is
    Ok(Found::Incomplete(some)) => … // `some.open()` names the places that could not be decided
    Err(refusal) => …                // there is no answer, `refusal.reason` says why
}
```

There is no way to the items that passes by this decision, and only `Found::new(items, open)` makes an
answer. A place that a language cannot decide goes into `open` with its reason.

## Questions and answers in JSON

Each file in [`oma-code-core/tests/json`](oma-code-core/tests/json) has a question and the reply to it;
the tests hold the program to them. Every reply has a `status`:

| `status` | Fields |
|---|---|
| `complete` | `result` |
| `incomplete` | `partial`: what was found. `open`: places that could not be decided, each with `why`. `omitted`: how many were left out because of `limit` |
| `refused` | `reason`, `message`, and `places` when the question has to choose between several |

An incomplete reply has no `result`, so it cannot be taken for the whole by mistake. An unknown field in a
question is an error.

## Work on it

Rust comes from [rustup](https://rustup.rs); `rust-toolchain.toml` names the version. In this folder:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

A commit that changes Rust files formats and lints them when cargo is installed. The workflow
`code-tool.yml` checks all of it on Linux, macOS and Windows.

Tests of a language that need its compiler find it in the folder that `OMA_CODE_TOOLS` names:

```sh
bun oma-code-typescript/scripts/typescript.ts --compiler target/tools/tsc/lib
OMA_CODE_TOOLS=$PWD/target/tools cargo test --workspace
```
