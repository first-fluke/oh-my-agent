# oma-code

One small program that answers questions about code: where a symbol is used, where it is declared, what
the compiler says about a file, which lines contain a text. It answers for TypeScript, JavaScript, Python
and Dart, and searches text in every file. A question starts what it needs and ends it again: there is no
daemon, no index, no cache on disk and no file watcher. Only the analysis server of a Dart SDK keeps a cache of
its own in `~/.dartServer`, as it does for every editor. In the temporary folder stay links to that cache, and the files
that an answer names with the types of Python or the library of TypeScript.

OMA fetches it at install and update. Coding agents ask it over MCP. OMA itself asks it which errors an edit has
brought, and `oma code check` asks it what is wrong in a Dart package: see
[Capability providers](../docs/capability-providers.md#oma-code).

| Crate | Content |
|---|---|
| `oma-code` | The program: one question on the command line, or many over MCP |
| `oma-code-core` | Questions and answers, files, text search, limits, started programs |
| `oma-code-syntax` | Outline, find and body of declarations, from a parser |
| `oma-code-typescript` | References, definitions and diagnostics with `tsrs`, the compiler of TypeScript 7 in Rust, which is built in |
| `oma-code-python` | The same with `ty`, and uses and definitions without it where no type decides |
| `oma-code-ty` | The parts of `ty` that it asks |
| `oma-code-dart` | The same with a resolver of our own, and diagnostics with the project's SDK |
| `oma-code-memory` | The allocator of the program |
| `vendor/salsa` | A copy of the crate in which `ty` keeps what it knows, with smaller tables, see below [Release](#release) |

## Rules

1. An answer is complete, or it says that it is not and names file, line and reason. An empty answer needs
   the same proof. Nothing is left out in silence.
2. Every started program ends with its question, also when the caller is killed. Memory and time are
   limited; reaching a limit is a refusal with that reason.
3. Files are read as they are on disk now. On a Mac and on Windows the text of a file that nobody has changed since Git
   looked at it comes out of Git's packs, unless it is a large one: it is the same, and to open the file would take
   longer. Lines and columns count from 1, a column is one character. Paths are relative to the root of the project,
   with `/` on every system.
4. Nothing is written into the project, and no question needs the network.

## Which files count

Those that Git tracks, also when a rule ignores them, and those that Git would add: the list of
`git ls-files --cached --others --exclude-standard`. Without a repository the `.gitignore` files count all
the same. Links are not followed. Packages in `node_modules` and other worktrees inside of the project are
left out.

What a generator or a build has made is ignored as a rule, and imports lead there. TypeScript follows them, but
names no use in such a file. What a build has made from other files does not say so: a name from there is open, unless
[its source is known](#which-module-an-import-means-in-typescript).

## A language

See [ADR 031](../docs/decisions/031-oma-code-new-language-rfc.md) for the progressive 5-layer RFC for adding a new
language and the agent optimization playbook.

A language fills the trait `Engine` with `references`, `definition`, `diagnostics` and `dependents`. It gets a `Context`:

| | |
|---|---|
| `files()` | All files of the project. Also `*.d.ts` and `tsconfig.json` that Git ignores; `is_ignored(path)` tells |
| `unignored_files()` | The same without these. Nobody has to look into folders that Git ignores, and what was built can be most of a project |
| `named(names, near)` | The files with one of these names, like every `pyproject.toml`, for a question about the files `near`. Nobody looks into every folder for them: Git's index has what somebody has added, and the others are looked for where they can matter |
| `files_in(folder)`, `lists(path)` | The files in one folder, and whether a single file belongs to the project. Nobody looks into the other folders for that |
| `files_that(is_it)` | Those of `unignored_files()` for which something holds |
| `files_at(places)` | Those of `files()` that lie at some places, which are files or folders, and a few more beside the way there. Nobody looks into the rest of the project. Nothing when most files lie there, because `files()` costs hardly more then |
| `index(near)` | The paths in Git's index, for a small part of what a list of all files costs. Some of them can be gone from the disk |
| `scan(language, look)` | One pass over the texts of a language, several at once. Those in which `look` finds nothing do not stay in memory |
| `scan_files(files, look, keeps)` | A pass over selected files. Only texts whose result passes `keeps` are saved for later reads |
| `has_seen_all()` | No other pass over all files comes. On Windows the system begins to take back what a process has seen of Git's packs, for which the caller would wait at the end |
| `files_with(language, names)` | The files in which one of the names stands, and which |
| `read(path)` | A text, once for a question: every step sees the same one |
| `read_outside(path)` | The same for a file of a package or an SDK |
| `start(command, usual_mb)` | A program for this question, see below |
| `work(usual_mb)` | Memory for a compiler that works in this process, see below |
| `changed(files)` | Files written since the question began, for programs that read the disk themselves |
| `check()` | May the question go on? For long work of its own |
| `beside(until)`, `join(beside, wait)`, `leave()` | The same question for work on another thread, which can end before the question does. Both have one set of limits, texts and lists, but what an answer says cannot depend on who of the two was faster. The work beside is given up when time or memory run short, and then `join` has no result |
| `afterwards(work)` | Something that can wait until the answer is out |
| `set_lasting(what)` | A program keeps what is worked out from here on, so the work goes on when the caller can wait no longer |

It returns an `Answer`:

```rust
match engine.references(&context, &symbol) {
    Ok(Found::Complete(all)) => …    // `all.items()` is everything there is
    Ok(Found::Incomplete(some)) => … // `some.open()` names the places that could not be decided
    Err(refusal) => …                // there is no answer, `refusal.reason` says why
}
```

There is no way to the items that passes by this decision, and only `Found::new(items, open)` makes an
answer. A place that a language cannot decide goes into `open` with its reason.

For `diagnostics` a language says about each file what the compiler found, or that the settings of the
project exclude it. Dart gets `pubspec.yaml` and `analysis_options.yaml` there, too; see
`Language::checking`. The compiler gets one look after the other, because what it says about one decides what else is
worth a look. It has read most of it by then. From a look on, files can have another text than on the disk, or not be
there at all.

`dependents` names the files in which something can be wrong because others have changed, those with the fewest imports
in between first. All three engines compare signatures before looking for imports. They follow changed names through
imports, re-exports and the signatures of declarations that use them.

This search reads all files of the project on several threads, while the compiler takes its first look on one. So in
TypeScript both go on at the same time, see `Engine::searches_beside`. What is wrong in the files of the question is more
urgent. The search is given up, and done once more after that look, when a fifth of the time is over before it can read,
or when both together have more than half of the memory that the question may have.

`references_of_files` has the uses of whole files: each import that names one of them, and each use of a name that
stands for it. A language that does not have it yet leaves it out. The refusal then names the languages that do.

## Programs that a question starts

A program ends when its `Process` is dropped, together with everything that it started. It ends as well when
`oma-code` is killed: on macOS and Linux a small shell waits at a pipe and then ends the process group, on
Windows the system ends the job. A thread looks at each program every 50 ms and ends it when it has too much
memory or takes too long, or when nobody reads the answer any more. When a pipe to a program closes, ask
`process.failure()`: it knows the limit, or what the program said before it ended.

`Server` is a program that answers questions in JSON: a language server, or the analysis server of Dart in
its own protocol. Many questions can be on their way at a time, and the answers come in any order.

```rust
let mut server = Server::start(&context, command, 50, Protocol::LanguageServer)?;
let asked = server.ask("textDocument/definition", &place)?;
match server.answer::<Vec<Located>>(asked)? { // a `Refusal` here: the server is gone, or a limit is reached
    Ok(places) => …
    Err(why) => …                             // it has no answer to this question, and the others go on
}
```

All questions of a user share a sixteenth of the computer's memory, and `usual_mb` says how much a program
normally needs of it. When too little is left, `start` waits. There is no process that manages this: each
program has a locked file in the temporary folder, and the system opens the lock when `oma-code` ends.

When the answer is out, its programs give their share back, because others wait for an answer. Only one process
at a time goes on after that, for work that lasts or that was left for `afterwards`.

`ty` is a part of `oma-code` and works in the process of the question, with a share from `work`. It gets the texts of
the project from the question, so each is read once, reads the installed packages by itself, and never writes. A mistake
of `ty` is an open place, and the question goes on. When a question is about errors, it gets the files that nobody asks
about without the bodies of most functions: `oma-code-ty/src/brief.rs` says which of them stay. Before it begins,
several threads read what it needs for certain. While it works, one more goes by the names in the files and reads what
they lead to (`oma-code-ty/src/ahead.rs`). Afterwards `ty` says which files it has read, and only their imports are
looked through for those that can mean another module. When only a file that was read on a guess has such an import, the
question is asked once more without guesses. `ty` keeps whatever it has worked out, so before the process comes near its
limit of memory an empty `ty` takes over and goes on with the places that are left. The types of Python that it brings
along are in the program, and a file of them that an answer names has to be on the disk: it is written to
`oma-code-<user>/types/<version>` in the temporary folder, and has the same path in every answer.

When the analysis server of Dart starts, it looks at every file of its cache to remove the oldest of them. With a few apps
these are 20,000 files. So it gets a folder with links to the folders of its cache, which nobody can list: it finds
nothing to look at, and reads and writes in its cache as before. The links stay in `oma-code-<user>/dart` in the temporary
folder. One server in 32 gets the cache itself and tidies it up. So does every server on Windows, for root, of another
Dart than 3.14, and when a file cannot be moved from the temporary folder into the cache, because it is on another disk.

From Dart 3.15 on the cache is one large file, `~/.dartServer/.analysis-cache/*.bin`. A server that may not write into it
does not read it either, so in a sandbox it would learn everything anew for every question. On a Mac it gets a copy then,
in `oma-code-<user>/dart/copies` in the temporary folder: the disk keeps only once what is the same in both, and the copy
is gone after the question.

Since Dart 3.12 the server also notes in its cache what each library has used of others, so that less is out of date after
a change. To read these notes and to compare them costs nearly every question more than they save, so `oma-code` starts it
without them. What an IDE leaves in the cache has the notes, and is of little use here: the first question about a project
links its packages once more.

## The compiler that is built in

`tsrs` works in the process of the question, so nothing starts, no message goes through a pipe, and a file is read once for
both. `oma-code-typescript` asks its checker directly and reads the syntax trees where the compiler has them, so there is no
copy of either. `work(usual_mb)` waits for its memory as `start` does. From then on the thread that looks at the programs
weighs this process, too: when it has too much memory or takes too long, the thread writes the refusal and ends the process
at once. After an answer the process ends without taking the compiler apart. When it still has to ask another engine for the
same question, as for the errors in a folder with several languages, the compiler gives its memory back first.

Most questions about names need a few files of a project. When one needs the whole project, all files that these import are
loaded at once, unless they have more text than a 32nd of the memory limit, about 40 MB. All projects of a question share this
text, because it can need a hundred of them. Those with thousands of asked places take little of it. In any other project the
checker gets each file only when it asks for it (`oma-code-typescript/src/late.rs`), and the project is loaded again with
these files in their order, until no other one comes. So it looks at each place twice. When very many files have a name like
`id`, they are looked at a few at a time, with about 10 MB of text, and so are the projects of a repository with hundreds of
configs. Where many configs take all they say from one, their projects have the same files and options. As long as the compiler
goes the same way behind the asked files, one of them answers for all (`oma-code-typescript/src/graph/inside/alike.rs`).

What is wrong in a file can depend on any other one in its project. Each can declare something for everyone, and where two
declare the same, the one counts that the compiler has read first. But a large project has thousands of files, and one question
needs the types of a few of them. So `oma-code` first goes through the files itself, on the way of the compiler
(`oma-code-typescript/src/trail.rs`). The text of a file says what it imports, and the resolver of the compiler says where that
leads. Only a file whose text leaves a doubt is parsed for it, and nobody keeps the tree: one with a call like
`import("./cart")`, with code in front of an import, or with an import that somebody has not finished. The compiler asks the
same resolver afterwards, which remembers what it has found (`lookups.rs`), and the library is parsed in the meantime. A
question can look at a project several times, with the texts from before an edit and with those of now. The walk and the resolver
stay for that, except for files with another text. Both begin again when an import can lead elsewhere (`Files::moves`): when a
file comes or goes, or when a `package.json` or a config has another text.

The same walk says who declares something for everyone, and how large the project is. When it has at most 400 files with code
in the repository, all of it is loaded at once, up to about 40 MB of text, because that takes no longer than to choose a part of
it. For a question about two of its files that goes up to 800, and for more of them to 1,200, because each file needs other parts.
Files that only declare something do not count, because the compiler has soon read them. Of all files to which a single one leads,
10 count at most: a generated module can pass on thousands of small ones that lead nowhere else.

The walk needs no list of the project. On Windows it takes about 60 µs to open a file, and 2 ms in a new worktree, where the
system looks at each file that somebody opens for the first time. A text out of Git's packs takes 10 to 20 µs. So in a
repository with more than about a thousand files a thread reads Git's index and opens the packs as soon as the question begins.
An index of 1 MB and more is read in parts by several threads. From then on a text comes from the packs, when the folder of its
file shows that nobody has changed it (`oma-code-core/src/states.rs`). The same look into a folder says which modules lie there,
and serves whoever lists the project afterwards. Other questions that go from file to file, and those on a Mac, begin with the
packs when files come slowly.

When a missing declaration can explain an error, every file counts that the config lists, imported or not, also one that nobody
has added to Git yet. With more than about a thousand files in the repository, only the folders are listed for that which the
config names in `include` and `files`, unless most files lie there. One list serves all configs that take these from the same
one.

In a larger project the compiler begins with the files of the question, the declaration files nearest behind their imports,
and all that declare something for everyone. Its checker gets each other file when it asks for it. Only what a module with more
than 32 imports passes on by `export * from "./cart"` is parsed ahead, by several threads, because whoever looks for one name
there needs all of it. The compiler begins again with all that came, until no other one comes. So it says the same as about the
whole project. A project with `references` is always loaded as a whole, because there the compiler finds files in other ways.

The question has a stack of 512 MB, as much as `tsrs` gives its own threads, because a compiler goes some calls deeper for
each level of the code. So have the threads that work with `ty`. When the stack is full all the same, the process ends, and
`mcp` answers that and how. A panic of the compiler is the failure of one question to it, and the answer names the place.

Its parser also tells `oma-code-syntax` what a file declares, without a project, a library or a checker. It never gives up:
it notes a mistake and goes on, and an answer names each of these places as not understood. It calls itself for whatever
lies inside of something else and knows no limit, so a text is read on a stack that is large enough for all its signs and
words, and most fit into the smallest one that a question has. A mistake in JavaScript can be a type of Flow. Then the text
is read again, and those of them that TypeScript does not have are made neutral before (`flow.rs`). What a file of Python
declares is read by the parser that `ty` has, which goes on behind a mistake in the same way, and what one of Dart does by
a grammar of tree-sitter. Whatever parser a language has, it hands in what it finds at the same place, `collect.rs`.

Its library is a part of `oma-code`, too. When an answer names a place there, the file is written to
`oma-code-<user>/typescript/<version>` in the temporary folder, where somebody can open it. When it cannot be written, the
answer has the line and its text all the same, and says why the file is missing.

## Its memory

The allocators of the systems serve programs that run for days: they keep the blocks of each size in pages of their
own, so that whole pages can become free again. A question asks for some hundred thousand small blocks and has ended
before that pays. So in `oma-code-memory` blocks up to 32 KB lie one behind the other, as somebody asks for them, and
one that is given back is for the next one of its size, in every thread. Larger blocks come from the system and go back
to it at once. On a Mac each of them has pages of its own for that. The allocator of macOS keeps such a block when it
comes back, hardly ever has a use for it again, and it counts for the limit of the question all the same. Leave its
`MallocLargeCache=0` out of a measurement: with it, a part of the memory in use does not count.

The parser of tree-sitter is C code and gets its memory from there as well.

Small ones stay in the process until it ends. So what the process has does not fall when a compiler gives its memory
back, and the limit of a question counts all of it. Whoever wants to know whether there is room for more takes off
what lies free, `free_mb()`: `ty` before it begins anew, and `tsrs` before it forgets the files of a project. Git's packs
lie in memory as well while a question reads them, and do not count: the system takes them back when somebody needs the
room.

## Ask it

```sh
oma-code references src/cart.ts Cart/total
oma-code body src/cart.ts Cart/total pay
oma-code search 'total\(' src --globs '*.ts' --ignore-case
echo '{"operation": "search", "pattern": "total"}' | oma-code ask --project ../shop
```

In a shell the fields of a question are options, `--ignore-case` for `ignoreCase`, and the usual ones need no
name; `oma-code --help` shows them. Paths are relative to the current folder, or to the one that `--project`
names; in the reply they are always relative to the project. The reply is the text that a coding agent gets,
see below, or JSON with `--json`. The exit code is 0 for an answer, also for an incomplete one, and 2 for none.

Programs use `ask`. It reads one question from the standard input and writes one reply, both in JSON. The exit
code is 0 when there is a reply, whatever it says.

Without `--project` a question is about the repository around the current folder. The whole disk and the home
folder are refused as a project. `--timeout <seconds>` replaces the usual limit, which is 60 seconds for most
questions. When the caller is killed, nobody reads the output any more; the program notices that and is gone
about a second later. An output that goes into a file always has a reader, so then the program goes on until it
has the answer, at most as long as its time allows.

`oma-code --version` starts nothing.

## Installed hooks

`oma-code hook <node> <cli.js> hook run --vendor <vendor> --event <event> [--matcher <pattern>]`
is for the installed wrapper. Both paths are absolute. Standard input is the original host payload.
Only a CLI with `omaHookProtocol: 1` in its package can use the shortcut. The last one is 29.21.1, because
most events still need Node and became slower. Change the protocol if a new handler, state path or routing
rule invalidates any early return in `src/hook/quiet.rs`.

For Claude and Codex a plain Read or a simple Bash command at a Git root can end silently before
Node starts. The first diagnostic look still runs. After Bash only a subset of read-only commands
qualifies, and on Windows only for Claude. Node handles possible skill loads, guards, edits, version
updates and anything uncertain. It gets the original arguments and bytes. Exit 2 leaves stdin for the
wrapper to run Node itself. Once the hook takes the input the wrapper must never repeat the event.

From the repository root, with CLI dependencies installed, Node, Bun, Git and Rust on PATH, run
`bun crates/oma-code/tests/hooks/parity.mjs crates/target/debug/oma-code` (append `.exe` on Windows).
It compares the executable with the TypeScript source across all host routes. A skipped call must
leave output, project and profile state, requests to memory and questions to oma-code untouched.

## For coding agents

`oma-code mcp` is a server for the Model Context Protocol, with standard input and output. Its tools are
`code_search`, `code_files`, `code_symbols`, `code_body`, `code_definition`, `code_references`,
`code_diagnostics` and `code_status`; [`offers.rs`](oma-code/src/offers.rs) has their fields and what a
model reads about them.

The server only hands questions on. Each gets a process of its own, as many at a time as the computer has
processors and at most 8. The others wait, and that is part of their time. A process ends when the host
cancels its question, when the host closes the input of the server, and when the server is killed. When an
update has taken the program away or put another version in its place, the reply says to restart the session.

Many hosts give a tool 60 seconds, so there is a reply after 55: the answer, or a refusal with the reason. The
first answer about errors in Dart can take longer on a slow computer, because the analyzer reads the SDK and
the packages once. It goes on with that after the refusal, and the next question finds what it has learned.
With `--timeout` the host has another limit.

A reply is text. Its first line says whether it is complete, and counts what happens at the places (for example,
`"Complete: 4 uses in 1 file (2 reads, 2 writes)."`). What is certain comes next, and at the end what could not be
decided, because a model that reads that first searches for everything again. Each reason stands once, above the
places that have it:

```
Complete except for 1 place: 1 use in 1 file (1 call). What could not be decided is at the end and can belong to the answer, too. Nothing else is missing.

shop/report.py
5:18 call:     return order.total()

Open, the type of `order` is not known:
shop/report.py
9:18:     return order.total()
```

Each use says what happens to the symbol there, because that decides which places a change breaks. Nobody has to open the
files for it. The syntax alone tells it, so it costs next to nothing:

| Text | JSON | |
|---|---|---|
| `read` | `read` | Its value is taken or handed on: `cart.total`, `sort(total)`, `const { total } = cart` |
| `write` | `write` | It gets a value or loses it: `cart.total = 1`, `{ total: 1 }`, `<Cart total={1} />`, `del cart.total` |
| `call` | `call` | It is called, or something is made of it: `total()`, `new Cart()`, `@total`, `<Cart />` |
| `type` | `type` | It says what something is: `let cart: Cart`, `class Order extends Cart`, `except Lost` |
| `named argument` | `label` | The name of an argument that sets it: `Cart(total: 1)` in Dart, `Cart(total=1)` in Python |
| `parameter` | `parameter` | It gives the symbol its value, like `this.total` in Dart, or asks for it by the name of a fixture of pytest |
| `declaration` | `declaration` | Another declaration of it, or one that overrides it |
| `import` | `import` | An import, or an export that passes it on |
| `text` | `text` | A text that names it: `Pick<Cart, "total">`, `getattr(cart, "total")` |
| `mock` | `mock` | A key of what a test puts in the place of its module |
| `other` | `use` | None of these, like `</Cart>` or a name in a comment |

In Dart and TypeScript a member belongs to those that it overrides or implements, and to those that override or implement
it, at any depth, because a call of one can end in the other. All their declarations have the kind `declaration`, and
their uses count like any other. Two that only override the same third one have nothing to do with each other, although
TypeScript's own search names them, too, and `super.total()` is no use of the one that calls it. In TypeScript that goes
by what the compiler takes for a base behind `extends` and `implements`, also by another name or as in
`Pick<Cart, "total">`, and never by what two types only have in common.

In Python a member belongs to those that it overrides and to those that override it, at any depth, because a call of one
can end in the other:

- Every other declaration of the member itself counts, too. These include a property's setter, the forms of an
  `@overload`, both branches of an `if` and the declaration in the module's stub.
- Only classes of the project count. For one that is made from a class of a package, like `class Work(Thread)`, the uses
  that go through the outer class stay out, and so does what a base does that nobody knows.
- When the class above can be one of several, each of them counts, as when `try` and `except` both import it, or with
  `Base = Fast if new else Slow`.
- A `Protocol` counts for the classes that name it as a base, and not for those that only have the same members.
- What takes the member from a class by the name of this class means exactly that one, and none below it, as `super()`
  does: `Store.save(disk, 1)`, `patch.object(Store, "save")`, `Item(price=1)`. In `cls(price=1)` and
  `replace(item, price=1)` it can be the one of a lower class.
- `__init__` and `__new__` belong to their class alone, because whoever calls a class says which one it is. So does
  `__total`, which Python calls `_Cart__total` in a class `Cart`.

When all uses with their lines are too much, their places stand alone: `src/a.ts: read 5:44, 8:31; import 1:10`.

Up to 20 places that could not be decided come with their line. Of more there is one line for each file:
`shop/report.py: 9, 14, 30`. A file with more than 100 of them has several, because what does not fit is left out line
by line. A `limit` holds for what was found and also for these places. Without anything that is certain the reply is
called incomplete.

What is missing as a whole stands in the first line, up to 3 of it. One path that does not exist, or one name
among several that the file does not declare, takes nothing away from the others:

```
Complete except for 1 file: 1 matching line in 1 file, but there is no lib. Nothing else is missing.
```

Neither does a language whose compiler is not installed, in a folder with several: its files are at the end, with the reason.

It has at most 32,000 bytes, because hosts cut off what is longer and do not say so. What does not fit is
counted, the reply is called incomplete, and it says how to see the rest.

## Questions and answers in JSON

Each file in [`oma-code-core/tests/json`](oma-code-core/tests/json) has a question and the reply to it;
the tests hold the program to them. Every reply has a `status`:

| `status` | Fields |
|---|---|
| `complete` | `result` |
| `incomplete` | `partial`: what was found. `open`: places that could not be decided, each with `why`. `omitted`: how many were left out because of `limit` |
| `refused` | `reason`, `message`, and `places` when the question has to choose between several |

An answer to `diagnostics` can also have `excluded`: files of the question that the settings of the project
leave out, so nobody looked at them.

The question can have earlier texts of files in `baseline`, all from the same time. Then the answer has only what is new
in these files since, and everything that is wrong in the others of `paths`. `"text": null` says that there was no such
file, so all of it is new.

With `"dependents": true` the answer also has the new errors in other files that use what has changed. The files of
`baseline` count as changed when they have another text now. One that is gone is among them, and `paths` need not have it.
When nothing has changed that others can see, as after an edit inside of a function, no other file is looked at. Without a
`baseline` all files of the question count as changed, and all errors in the others as new. Dart settings can affect
the whole project, so a change to those files leaves an entry in `open`.

| | |
|---|---|
| `"elsewhere": true` | Of an error: nobody has asked about this file |
| `elsewhere.files` | So many files use what has changed |
| `elsewhere.text` | What is wrong there in words, for a coding agent: each message once, the nearest files first, and of many where they lie. It is missing when nothing is wrong |
| `"why": "late"` | In `open`: there was no time left for this file, and for as many more as the message says |

An error there is new when none with this code stood at this place before. Its words do not count, because they often say
what the changed thing is now. Neither do warnings. The files of the question come first, and their errors are never
missing. After them come the others, the nearest first. When two thirds of the time are over nobody begins with another
file, and the rest is for the question which errors were there before. The time is that of every question, or `withinMs`
milliseconds since it began. Then the answer comes, whatever the compiler does.

`symbols` and `body` take one `name` or a list of them, and answer for all in one pass; the texts of `body` come in
the order of the names. A name that the file does not declare is one of the `open` places, and so is a path in `paths`
that does not exist. When nothing of it is there, the reply is a refusal, as for one alone. That nothing in the project
has a name is an answer: `symbols` says it in a `note` when the other names are there.

One to `references` can have a `note`, which names what the uses are of when the question does not say it. In a
pattern, `{ title }` in TypeScript and `:final title` in Dart take a property and make a variable, and `item.title`
in TypeScript can be a property of each class that `item` can be. The answer then has the uses of all of them, up
to 8. In the text the note stands in the first line.

A `path` alone asks `references` for the uses of the file itself: every import that names it, and every name that
stands for it then, like `cart` in `cart.total` behind `from shop import cart`. A name that means a file asks for the same.
Each part of `shop.cart` has its own: `shop` is `shop/__init__.py`, and a folder without one has no file to ask about. So
far this is for Python only.

An incomplete reply has no `result`, so it cannot be taken for the whole by mistake. An unknown field in a
question is an error.

## Errors in TypeScript and JavaScript

A project decides what is wrong in its files. A file belongs to the nearest `tsconfig.json` or `jsconfig.json` above it
that lists it, or to one that this config names in `references`. When none above lists it, the nearest one counts whose
files import it.

The config can also lie elsewhere. The types of a library are in `types/index.d.ts`, for example, and the only config is
that of their tests in `test/types`. When none above the file has it, any other config counts that lists it, and when none
does, any whose files import it. When several do, the closest 4 of them are asked. An error that only some of them find is
open, because nobody can say which one counts.

When no project has the file, nobody knows with which settings somebody looks at it. The compiler takes those of the
nearest config above, or those that an editor takes when there is none. The answer calls only that an error which the
compiler also finds with other settings: everything is turned off there that makes it strict, and everything is there that
can explain something, like all packages in `@types` and the newest standard library. All else is open, with the name of
the config. So is each name and each package that it does not find, because `types`, `lib` or `paths` can bring it.

The compiler is always TypeScript 7, and the answer has to be that of the project's own compiler. Versions 6 and 7
changed what a config means by the options that it leaves out. So for an older project the compiler is told what that
version takes:

| TypeScript before | What the compiler is told when the config does not say it |
|---|---|
| 7 | `baseUrl`, when it is there, leads to modules as before. When packages are found in the old way (`moduleResolution` is `node`, `node10` or `classic`, before version 6 also by default), `resolveJsonModule`, `resolvePackageJsonExports` and `resolvePackageJsonImports` are `false` |
| 6 | `strict` and `noUncheckedSideEffectImports` are `false`, and `libReplacement` is `true`. `types` has all packages in `@types`. `target` is `es5`, or what belongs to a `module` of Node. `module` is `commonjs` for the targets `es3` and `es5`, and else `es2015`. Files outside of the config's folder are no error |
| 5.6 | `strictBuiltinIteratorReturn` is `false` |
| 4.4 | `useUnknownInCatchVariables` is `false` |

The version is that of the installed package `typescript` nearest above the config, also when a `package.json` asks
for another one. When none is installed, the nearest `package.json` that asks for `typescript` counts, with the newest
major version that it allows. When nothing says a version, the config is read as TypeScript 7 reads it. A range
without an end, like `>=5`, `latest` or `catalog:`, says none.

A few checks are different in TypeScript 7 whatever it is told. Errors of an older compiler are missing for a default
import that needs `esModuleInterop`, and with the target `es5` for loops over iterators and for newer regular
expressions. On the other hand a script without `strict` is read as strict code, in which `package` cannot be a name.

## Which module an import means in TypeScript

An answer goes to the source of a package of the repository, also when nothing is built yet. There an import can mean
something else than in the project that uses the package, for example when both have `@/*` for their own `src/*`:

- When others get what a build makes of the package, because its `package.json` names `./dist/index.js`, the config of
  the package says what its imports mean. The same holds for a project that a config names in `references`.
- When they get the source itself, because `package.json` names that or the `paths` of the project lead there, it is a
  part of the project that uses it, and the config of that project counts. The compiler does the same.

A test often imports what others get, `../dist/index.js`. That leads to the source, too, whether anything is built or
not. A config says which one it is when it has `rootDir` and `outDir`. Otherwise it is the TypeScript file with the same
name in `src`, `source` or `lib` beside `dist`, or in the package itself. The place is open when no source has the name of
the file or several have it, and when the source does not have what is taken from there.

Two files of a project can both have a `declare module "*.png"`, or one of them has a `"*"`. The compiler takes the
pattern with the longest text in front of the star, and of two that are alike the one that it reads first: `files` in the
config come before `include`, and both count in their order. `references` to the other one names every import as open that
would lead there if this one came first. When another project has the file with the import, too, and reads this one first,
it is a use.

A package can have one, too, as Vite has in `vite/client`. The compiler reads the package where it comes to the first
import that leads there, also by way of another package. `definition` looks for that import, and so it names the file that
the compiler takes.

## What a key means in TypeScript

In `const cart: Cart = freeze({ total: 1 })` the compiler makes a type from the object itself, so for it the key is the
only declaration of `total`. An answer goes by what the calls around the object take, like `C extends Cart`, by what is
expected of their result, and by what the other values of such a call ask: in Node's
`setTimeout(show, 100, { total: 1 })` it is `show` that has to take the object. A template with a tag is such a call,
too. When one object of a call has to fit another one, what is asked of one of them holds for both. But in
`run({ total: 1 }, order, show)` for a `run<T>(one: T, two: T, by: (one: T) => void)` the order says what `T` is, so
the key is one of an order, and `show` has to take the order.

The key is a use when the compiler refuses the object as soon as nothing but the property gets another name. The same
holds where TypeScript says nothing about what it expects, and its own search leaves the key out: in a list that is
spread, as in
`const all: Cart[] = [...(isFull ? [{ total: 1 }] : [])]`, behind a key that is a value, as in
`{ [name]: { total: 1 } }`, in front of `satisfies`, as in `const cart: Cart = { total: 1, tax: 1 } satisfies Paid`,
in what a `get` gives back, as in `{ get cart() { return { total: 1 }; } }`, and in what a function gives back for types
that take different things, as in
`((name: string) => Cart) | ((id: number) => Cart)`. When a type says two things about a name, as
`{ cart?: Cart } & { [name: string]: Order }` does about `cart`, it holds for both, and TypeScript's own search knows
only one of them. The key is open when the compiler can take the object all the same:

- the property can be missing, and the object has others of the same type
- something like `...cart` stands in the object, too
- another form of the function takes these values, too, like the one for all objects of lodash in
  `some([{ total: 1 }], isBig)`, or the function takes other types beside this one, as in `Cart | object`
- nothing but the default of a type parameter asks for the property, as in `query<T = Cart>(by: T): T`
- a function gives back a table with any name, and what is expected has members that can be missing, as in
  `const all: { cart?: Cart } = Object.fromEntries([["cart", { total: 1 }]])`
- a function with several forms is given or comes back, and another one of them fits as well, like the one that only
  reads in `const set: (next: Cart) => void = signal({ total: 1 })` for a
  `signal<T>(one: T): { (): T; (next: T): void }`

It is open, too, where only the compiler can say what is asked:

- only who calls a function says which member is meant, as in `read({ total: 1 }, readCart)` for a
  `read<T>(all: T, by: <K extends keyof T>(key: K) => T[K])`
- what comes back and what is expected are made with the same alias, as in
  `const keys: Keys<Cart> = keysOf({ total: 1 })` for a `type Keys<T> = (keyof T)[]`: then TypeScript goes by what
  stands in the brackets
- a value has to fit a condition, as in `pick<T, S extends (T extends string ? Order : Cart)>(of: T, one: S)`: then
  every key in such a call is open

An object that has its type before it comes to such a call is not named: in `const cart = { total: 1 }; show(cart);` the
key declares a property of its own, and TypeScript's own search leaves it out, too.

`definition` at such a key goes by the same: it names every property that the key can mean, and says so when nobody can
tell all of them.

## Names in a page

Only the compiler of a framework knows what every name in a page like `cart.vue` means. Still, `references` reads what
the page declares itself — variables, functions, props — so that a name of the page is not taken for a member from
elsewhere, leaving far fewer places open.

## Which module an import means in Python

In a repository with several packages `tests.utils` or `config` can be several files. `ty` takes the same one for
every import, but Python goes by the program that runs. An answer follows Python, and searches in this order:

1. where the program begins. For a module these are the sources of its package, for a script its own folder. For a
   test it is what pytest puts first: the first folder above it without an `__init__.py`, and the same for every
   `conftest.py` above it.
2. the package that the file lies in, then those around it
3. all other packages of the repository

A file can change where Python looks. The folder of `sys.path.insert(0, folder)` and `monkeypatch.syspath_prepend(folder)`
comes before all of these, and that of `sys.path.append(folder)` behind them. Of several in front the last one comes
first, and of several behind the first one. This counts for an import when the program has come there before: in the file
itself, in a file that it imports, or in the `__init__.py` of a package around one of them. For a test each `conftest.py`
above it counts, too, with what that one imports, but the folder of the test stays in front. The text has to say which
folder it is, as with `Path(__file__).parent / "app"`. When it does not, or when a condition or a call decides, nobody
knows which one comes first.

The settings of the tests do that as well. The folders of `pythonpath` for pytest come behind that of a test and those with
a `conftest.py`, and before all others. For a file that is no test they can come first, because nobody knows whether pytest
runs it. The same goes for `PYTHONPATH = {toxinidir}/app` in `tox.ini`, `setup.cfg` and `pyproject.toml`.

When `addopts` has `--import-mode=importlib` or `append`, pytest puts no folder of a test in front, and those of
`pythonpath` come first. With `importlib` the folder of the test counts only when no other one has the module. With
`append` it comes last, behind those with a `conftest.py`. Only `python -m pytest` puts the root before these, so a module
that both have is open. It is open as well when the settings of two folders choose different modes, because then it depends
on where somebody starts pytest.

A call with the name of a module, like `importlib.import_module("shop.cart")` or `pytest.importorskip("shop.cart")`, counts
like an import of it, also when the same file calls the function by another name. The text can stand there or in a value of
the same file, and in pieces like `f"{SHOP}.cart"` or `SHOP + ".cart"`. When it can be one of several, as with
`"shop.cart" if is_new else "shop.basket"`, each of them counts. A name with a dot in front lies in the package that the
call gets: `import_module(".cart", "shop")`, or that of the file for `__package__` and `__name__`.

Only `references` reads the whole project. Without that an answer looks into fewer files for this: the asked one, each
`conftest.py`, and what a test or a program imports from the folders around it.

A package with an `__init__.py` hides folders without one, wherever these are. When it says that others share its
name, as with `pkgutil.extend_path`, each of its modules is searched in this order. A file that imports another module
with its own name is not that module: `import yaml` in `examples/yaml.py` means the installed package, also for the
files beside it.

A folder without an `__init__.py` is a package, too, when its files import each other by their whole names or with dots,
and no test lies in it. No program begins there, so a `typing.py` in it hides nothing.

A package of the repository can be installed as a link or as a copy, as with `uv sync --no-editable`. Its file in the
repository is meant in both cases. For a copy that is the one with the same name and text. When it was changed after the
copy was made, the place is named as open.

A package has a module as soon as any file has imported it. So `shop.cart.Cart()` is a use of the class in `shop/cart.py`
also in a file that says only `import shop` or `from . import shop`. When the `__init__.py` of the package can give the name
`cart` to something else, the place stays open. For all others it counts as if the file imported `shop.cart` itself.

The stubs of `shop` can lie beside it in `shop-stubs`. A name and its stub are one declaration.

Where Python can take one module or another, every place that depends on it is named as open, with both files:

- one in the sources of a package and one beside them, like `shop/src/config.py` and `shop/config.py`
- one of the repository and an installed one. That of the repository comes first where the program begins, in the root
  of the project and its `src`, and in folders that the settings of `ty` name.
- one of the repository and one of Python itself, like `secrets`. When `ty` finds the one of the repository, and that
  has what the import takes, it is meant.
- modules of two packages, when the file lies in neither of them
- two of the repository, when a file changes `sys.path` in a way that nobody can follow

## What a value is in Python

`ty` says to which class a value belongs. In these cases an answer knows more than `ty`:

- A function does not say what it gives, and `@cached_property`, `@cache`, `@lru_cache`, `@contextmanager` or
  `@asynccontextmanager` hides it. `ty` is asked once more without them. Behind a decorator of the project the place stays
  open.
- The setter of a property says that it returns something, as with `-> "Shop"`. Then `ty` knows no type for the property,
  and it is asked once more without this.
- A class has `self.cart = Order()` where one above it has `self.cart = Cart()`, and both methods have the same name. In
  the class itself this is an `Order`.
- `super().total` is a property or a variable of the class.

## What an answer does not promise

An answer names nearly everything that it does not know. These things it leaves out without a word. To look for most
of them would cost more than the rest of the answer:

- `dependents` in Python and Dart follows declarations and their annotations. A change to a return type inferred only
  from a function body can go unnoticed.
- `dependents` in TypeScript follows the syntax of declarations. A function body counts when the return type is
  inferred, except when the function returns only JSX elements or literals, or returns nothing.
- `definition` in TypeScript: what other files add to a type with `declare module "./cart" { interface Cart { … } }`,
  when the place leads to a declaration without them. They are looked for only when a type on the way asks for all that
  the cart has, as in `Cart extends { total: number } ? Full : Empty`. So the answer for `Cart` itself has only the
  declaration in `./cart`, and one more form of a function, or a member that hides the one of a base, does not count.
- `definition` and `references` in TypeScript: what an installed package adds to a type of another package, and what a
  file adds to a module as a whole. Such a type can choose something else because of it, and then a member behind it
  belongs to another type. In a whole project with more than about 40 MB of text that holds for types of the standard
  library, too. There, what packages add is looked for only when the compiler does not find a name, when something does
  not fit, or when a place stays open.
- `references` in TypeScript: what a name means in a second project. When several projects have the same file, the one
  whose config is nearest to it says what the names in it mean. Others are asked about an import only when several files
  have a `declare module "*.png"` for it, and about members only when few files show that another file adds to a type on
  the way, and that this one belongs to some of these projects and not to all. What files add to a type of the standard
  library, like `Window`, does not count for that.
- `references` in TypeScript: who else describes a module. When a package has a `declare module "*.png"`, too, as Vite and
  Next.js do, or another file has the same `declare module "cart"` without a star, the compiler can take that for an
  import. The answer counts the import as a use all the same.
- `references` in TypeScript: members that have to do with each other only through a class or an interface of a package or
  of the standard library. When `Row` and `Line` extend the same class of a package, a call that this package makes of
  their `run` is not named, and neither is one through a value of its type. The same goes for a class of which nobody
  knows the base, because the package is not there. Static members belong to nobody else, and without a `total` of its
  own `class Row extends Basket implements Cart {}` does not bring `Basket.total` and `Cart.total` together.
- `references` in TypeScript: most names that stand in a text. Those in `Pick<Cart, "total">`, `Omit<Cart, "total">`,
  `"total" in cart` and `vi.spyOn(cart, "total")` count when the type of the cart says so, with `"kind": "text"`, and the
  keys of a mock like `vi.mock("./cart", () => ({ total: … }))` with `"kind": "mock"`. When no type says so, such a text
  is not named as open, either. In a call like `pick(cart, "total")` the text can count when the selected signature
  checks the key against `keyof T` and the compiler says that `T` is `Cart`. Left out are `const key: keyof Cart = "total"`,
  `cart[key]` with such a key, the keys of `Record<keyof Cart, string>`, and an object for whose type nothing but such
  names says something, as in `named({ total: 1, tax: 1 }, keys)` for a `named<T>(one: T, keys: (keyof T)[])` and the
  keys of a cart. The language server leaves all of them out.
  The same goes for whoever gets a whole module and takes a named export out of it, like a router with
  `lazy: () => import("./cart")`. Only a default export is named there.
  `cart["total"]` and `Cart["total"]` are uses like any other.
- `references` in TypeScript: what a key has to fit when only the compiler can tell, and another value of the call asks
  for something else. In `run(show, { total: 1 }, tell)` for a
  `run<F extends (one: Cart) => void, S extends Parameters<F>[0]>(by: F, one: S, to: (one: S) => void)` the key goes by
  what `tell` takes, and nothing is said about `show`.
- `references` in TypeScript: which signature a call takes, when the function has several and nobody knows the type of an
  argument, because a package is not there. The compiler takes the first one that fits. `make(one).total` and
  `make(one).cart.total` are open then. Where the value goes on through a function or a second variable, as in
  `make(one).map((cart) => cart.total)`, the answer says what belongs to the first signature.
- `diagnostics` in TypeScript can miss an error that only another file introduces. For example, a module can add a
  required field to an interface with `declare module`. In a large repository the first check takes the imports and the
  declaration files of the project. It looks for other declarations only if they could explain an error. A new
  `.d.ts` outside the folders above the file can also be absent from that first check until somebody adds it to Git.
- `diagnostics` in TypeScript: packages that change a type for the whole project, when only other packages import
  them. `@types/node` does that with `setTimeout`. What the files of the project import themselves is loaded, and the
  packages behind it are searched only when a name is missing.
- `definition` in Python: the member of the lower class when a value can belong to a class or to one made from it.
  `cart = Order() if new else Cart()` is only a `Cart` for `ty`, so `cart.total` leads to that of `Cart`.
- A new package file that nobody has added to Git can be missing from Python `definition` and `diagnostics`
  (`pyproject.toml`, `setup.cfg` or `setup.py`) and TypeScript `diagnostics` (`package.json`)
  when it lies in a folder that Git knows already and that is neither above a file of the question nor above or beside
  another package. These questions do not list all files, so nobody comes by it. Then an import from another package does
  not find the modules of this one, until somebody adds the file.
- Everything about an import in Python: what other files than [these](#which-module-an-import-means-in-python) have done
  to `sys.path` before, such as a program that puts a folder in front and then imports this file, or a file that an
  imported one imports. A `PYTHONPATH` that a Makefile or a container sets is one more, and so is an `--import-mode` that
  stands only in the command for pytest. The import counts as if nobody had done it, so it leads to another file with the
  name when the project has one. The same goes for a call that gets the name of a module in another way, like a constant of
  another file in `import_module(names.CART)` or one of a tuple in `import_module(NAMES[0])`, and for `load("shop.cart")`
  when `from tools import load` gives `import_module` this name.
- TypeScript and Dart `definition` can miss a new `package.json` or `pubspec.yaml` in a folder Git already tracks,
  away from both the files in the question and other packages. Adding the file to Git makes it visible.
  A search for uses still looks in every folder, even when it starts at a use.
- `references` of a whole file in Python: places outside of Python files, like `python -m shop.cart` in a script or
  `gunicorn shop.cart:app` in a container. Only the settings of packages and those of pytest and tox are read:
  `shop = "shop.cart:main"` in `pyproject.toml` counts. The other texts there and in Python files are open when they have the
  whole name of the file, also among other words (`"python -m shop.cart"`, a program with `from shop import cart`), or its
  path with the ending (`"scripts/cart.py"`). Not named are a text with only the last name (`"cart"`, `"/shop/cart"`,
  `"cart.json"`), comments, docstrings but for their examples, and what loads the file without its name:
  `import_module(f"shop.{name}")`, `python -m shop` for `shop/__main__.py`, or pytest, which finds `conftest.py` and
  `test_cart.py` by itself.
- `references` in Dart: a use on a value of type `dynamic`, when only a program of somebody else can have both files.
  What the programs of the project can have is said by its `pubspec.yaml` files and its imports. Those of others count
  when both packages can be published, and not when one of them says `publish_to: none` or has no version.
- `references` in Dart: uses that no file of the project shows. `jsonEncode(cart)` calls `Cart.toJson` inside of the
  SDK, a function with `@pragma('vm:entry-point')` is called from outside, and `make(Cart.new)` hands on a
  constructor, so that `create(total: 3)` in `make` sets `Cart.total`.
- `references` in Dart: names in comments, like `[Cart.total]`, which the analyzer does count, and names that stand
  only in a text, like `json['total']`.
- `references` in Dart: files that are not Dart, like `build.yaml`, `dartPluginClass` in `pubspec.yaml`, and the keys
  of `.arb` files.
- `diagnostics` in Dart: errors in `lib/fix_data.yaml`.
- Everything on a Mac and on Windows: that a program has changed a text at the checkout (`filter` in `.gitattributes`),
  when it kept the size of the text, and nobody has checked the file out again since the rule for it is gone. As long as
  the rule is there, such a file is opened.
- Everything on Windows: what a program has written into a file that it still has open, or under a second name of the
  file (a hard link). The folder shows the old state of the file then, and `git status` can miss it as well, unless
  somebody has turned `core.fscache` off.

## Benchmark

On 27 December 2026 three tools answered the same questions about code: `oma-code 0.3.1`, Serena 2.1.0 and Gortex
0.64.14. The questions are about nine public repositories, three each for TypeScript or JavaScript, for Python and for
Dart. No tool had been asked one of them before. Each was asked once, and its first answer counts. Serena was asked the
Python questions in two set-ups, once each, and the better one counts.

### Right answers

| | Asked | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| Text search | 390 | 390 | 390 | 366 |
| Files by name | 48 | 40 | 48 | 45 |
| A symbol by name | 81 | 81 | 81 | 66 |
| Text of a declaration | 58 | 58 | 58 | 58 |
| Outline of a file | 36 | 36 | 35 | 27 |
| Uses of a symbol | 72 | 72 | 63 | 23 |
| Symbols without a use | 15 | 15 | 14 | 9 |
| Definition | 42 | 42 | 40 | 15 |
| Errors of a file | 60 | 59 | 60 | 35 of 40 |
| After a change on disk | 81 | 81 | 80 | 33 of 71 |
| **TypeScript, JavaScript** | 291 | 288 | 277 | 214 |
| **Python** | 297 | 296 | 297 | 240 |
| **Dart** | 295 | 290 | 295 | 223 of 265 |
| **All** | **883** | **874** | **869** | **677 of 853** |

Gortex does not report errors for Dart, so 30 questions do not count for it. Without these 30:

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Right | 98.9% | 98.4% | 79.4% |
| 95% interval | 98.0–99.4% | 97.3–99.0% | 76.5–81.9% |
| Wrong, or incomplete without saying so | 9 answers | **7 answers** | 98 answers |
| Right, when each kind counts as often as agents ask it | 99.2% | **99.97%** | 91.6% |

- `oma-code` was right 14 times where Serena was not, and Serena 9 times where `oma-code` was not. A difference this
  small can be chance. `oma-code` is ahead in TypeScript and JavaScript, in uses and definitions, where it has
  everything right.
- Serena has everything right in Python and in Dart, and it is ahead when each kind counts as often as agents ask it. Of
  100 of their calls 89 search for text, 4 ask for files by name, 4 for errors, and 3 for all the rest. Serena has
  everything right in the first three, `oma-code` only in the first.
- The nine wrong answers of `oma-code` miss nothing, but each names something false. In eight of them a mask like
  `*cart*` also brought the files in every folder with a fitting name. `0.3.2` repairs this. In one, an error was
  reported that the compiler of the project does not report, because the only `tsconfig.json` for this file lies in
  another folder. `0.3.3` repairs this.

### Time and memory

The median for one question when everything is warm, and in brackets what 95 of 100 stay below. Only right answers
count.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 | Memory of `oma-code`: median, most |
|---|---:|---:|---:|---:|
| Text search | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) | 3 MB, 15 MB |
| Files by name | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) | 2 MB, 3 MB |
| A symbol by name | 27 ms (75 ms) | 261 ms (1.1 s) | 12 ms (335 ms) | 4 MB, 18 MB |
| Text of a declaration | 13 ms (29 ms) | 106 ms (146 ms) | 4 ms (10 ms) | 2 MB, 5 MB |
| Outline of a file | 14 ms (31 ms) | 107 ms (112 ms) | 8 ms (22 ms) | 2 MB, 3 MB |
| Uses of a symbol | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) | 5 MB, 129 MB |
| Definition | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) | 4 MB, 68 MB |
| Errors of a file | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) | 53 MB, 301 MB |

`oma-code` starts a new process for every question and has no index. The other two are servers that keep running, and
both make an index. What that costs was measured with `oma-code 0.3.0` on three other repositories, one for each
language. In each field: `oma-code` / Serena / Gortex.

| | TypeScript | Python | Dart |
|---|---:|---:|---:|
| First right answer, nothing prepared | 0.1 / 22 / 47 s | under 0.1 / 4.7 / 34 s | under 0.1 / 13 / 16 s |
| First right answer, index there | under 0.1 / 16 / 2.1 s | under 0.1 / 3.8 / 2.0 s | under 0.1 / 11 / 1.6 s |
| Memory at rest, after all questions | 0 / 2.8 / 2.1 GB | 0 / 1.2 / 0.7 GB | 0 / 1.1 / 0.2 GB |
| Most memory, index included | 0.15 / 3.1 / 4.9 GB | 0.06 / 1.2 / 1.7 GB | 0.2 / 1.1 / 0.9 GB |
| Index on disk | 0 / 72 / 362 MB | 0 / 29 / 331 MB | 0 / 40 / 217 MB |

Serena can start without its index, as in the first row. Its documentation recommends to make it first, and then the
first answer comes after 9 to 39 s.

One cost of `oma-code` is not in the tables: the first question about errors in a Dart file, while the cache of Dart's
analyzer is still empty. For five files of one project it took 0.6 to 13 s, depending on what the file imports, and up
to 0.9 GB of memory. With the cache there it took 0.2 to 2.1 s and 0.2 GB.

### In the hands of an agent

These questions show whether an answer is right, not whether an agent works better with it. A small trial on 27 December
2026 looked at that. Claude Code 2.1.358 with Sonnet 5.6 did three tasks in three public projects, one for each
language: give a field another name everywhere, repair a fault, and list the lines that a change breaks. It did each
task twice with text search alone, with `oma-code 0.3.1`, with Serena 2.1.0 and with Gortex 0.64.14. All 24 runs solved
their task, so the trial says nothing about which tool helps to solve more. No tool lowered the price of the model
either. This price comes from how much text the model reads and writes during a task, not from how fast a tool answers.
Beside text search alone it was 1.12 times as high with `oma-code` (chance leaves 0.97 to 1.28 open), 1.10 times with
Serena (0.96 to 1.25), and 1.63 times with Gortex (1.42 to 1.87). Gortex hardly ever reported an error after a change on
the Windows computer of the trial, so its number can differ elsewhere.

### What is not fair or not certain

- We wrote the questions and graded the answers ourselves. The questions and the names of the repositories are not
  published, because later versions will be asked them again. So nobody else can repeat this test yet.
- The kinds of questions, and how often each is asked, come from the calls of agents that had Serena as their tool.
- Serena and Gortex had made their index and answered a first question before the test began. `oma-code` had no such
  start, and its cache for Dart was empty.
- Both ran in the best of several documented set-ups, and with longer time limits than a user has. The set-ups were
  chosen with other questions, except for Serena in Python: with Pyright it had all 297 questions right, with `ty` 287,
  and the better one stands in the tables. The 15 s of Gortex for errors are such a limit; its own is 5 s.
- The right answers for uses, definitions and errors come from the same engines that the tools use. Pyright, `tsserver`
  and the analysis server of Dart, which Serena runs, gave the first list. TypeScript 7 and `ty`, which `oma-code` has
  inside, checked it for TypeScript and Python. Where they differed, we read the code.
- The mistakes of `oma-code` in the first test, below, had been repaired before. The versions of the other two are
  older than both tests.
- Only the three languages that `oma-code` knows were asked. The other two know many more, and they also edit, rename
  and trace calls.
- There were 885 answers to grade. In two of them the expected answer was too narrow. They were left out for all three
  tools before `oma-code` was asked.
- After a change on disk the question came at once. Asked again 5 seconds later, Gortex had 12 more of them right.
- The three were not asked in turns, and the computer was busy with other work. Small differences in time mean
  nothing. Four kinds were asked once more in turns, on known repositories. The medians of `oma-code` / Serena / Gortex
  were 11 / 116 / 22 ms for a text search, 10 / 66 / 5 ms for files by name, 20 / 294 / 8 ms for a symbol by name and
  9 / 66 / 4 ms for the text of a declaration.
- Serena's documentation prefers its paid plugin for JetBrains IDEs. It was not measured.

### The first test

On 25 and 26 December 2026 the tools had answered 661 other questions, drawn for rare and difficult forms. `oma-code
0.2.2` had 636 right, Serena 603, and Gortex 281 of the 633 that it offers. Wrong, or incomplete without saying so,
were 1, 33 and 167 answers. In Python the lead of `oma-code` over Serena, 208 to 203 of 224, can be chance. These
questions are known by now, so they only show whether an old mistake comes back. `0.3.1`, `0.3.2` and `0.3.3` have 658
of them right, question by question the same. In 2 they name themselves what is missing, and 1 they refuse.

These are the best set-ups. After a fresh installation Serena had 589 of the 661 right. Gortex was asked only about
errors in this way, and had 25 of 43 right instead of 39. Two of the three Python projects set Pyright to `strict`.
Errors that Pyright reports only for this reason count as right, because the project asks for them. Without this rule
Serena would have 596, and 582 after a fresh installation, and Gortex 19.

### Conditions

- **Computer**: Apple M5 Pro, 24 GB, macOS 27 (`arm64`).
- **`oma-code`**: as released, with `tsrs 7.1.0` and `ty 1.5.0` inside, and the Dart SDK 3.14.3.
- **Serena**: with its language servers. The configuration names every package folder of a TypeScript repository,
  Pyright 1.1.414 runs in the Python environment of the project, and Dart has the SDK 3.14.3. With `ty 1.5.0` in place
  of Pyright it had 287 instead of 297 Python questions right, and 194 instead of 203 in the first test.
- **Gortex**: with `typescript-language-server` and `ty` for errors.

### Large public repositories on Windows

On 29 December 2026 we compared matched local release-profile builds of the
[`0.3.3` source](https://github.com/first-fluke/oh-my-agent/commit/55765d4d36838b82c575312942d931067fc9fab1) and the
[`0.3.5` source](https://github.com/first-fluke/oh-my-agent/commit/0dc9dcba0ecf8ca7bff8011fa1b2f1b22ad848f4)
(`0dc9dcba0`) on three large public repositories (PostHog / TypeScript, Home Assistant Core / Python, and Flutter /
Dart). These numbers apply to matched local builds at those commits — not an npm package, a published binary release, or
a moving `main` branch.

| Repository / language | Question | Wall s (`0.3.3 → 0.3.5`) | Median wall ratio | Peak commit MB (`0.3.3 → 0.3.5`) | Complete matches |
|---|---|---:|---:|---:|---:|
| PostHog / TypeScript | Definition | 0.134 → 0.036 | 0.302 | 82 → 66 | 3/3 |
| PostHog / TypeScript | Diagnostics | — | — | — | 0/3 |
| PostHog / TypeScript | References | 0.014 → 0.014 | 0.999 | 45 → 45 | 3/3 |
| Home Assistant Core / Python | Definition | 0.064 → 0.020 | 0.313 | 32 → 24 | 2/3 |
| Home Assistant Core / Python | Diagnostics | 0.106 → 0.055 | 0.525 | 48 → 37 | 3/3 |
| Home Assistant Core / Python | References | 0.224 → 0.070 | 0.311 | 35 → 34 | 2/3 |
| Flutter / Dart | Definition | 0.051 → 0.022 | 0.432 | 27 → 22 | 3/3 |
| Flutter / Dart | Diagnostics | — | — | — | 0/3 |
| Flutter / Dart | References | 0.118 → 0.076 | 0.647 | 32 → 34 | 3/3 |

- Warmed checkouts, one new process per question, one priming pass and 24 timed passes per build (two timed passes for
  PostHog and Flutter diagnostics), only stable identical complete JSON answers included (19/27 pairs; identical answers
  show parity between builds and do not prove correctness). `Median wall ratio` is the median of per-question
  `0.3.5 / 0.3.3` ratios calculated before rounding, not the ratio of the rounded medians in `Wall s`.
- Diagnostics did not qualify for PostHog (`0/3`: sample 1 hit the 1,250 MB limit in `0.963 → 1.576 s`, samples 2 and 3
  were incomplete) or Flutter (`0/3`: refused because packages were absent from the shallow checkout). Home Assistant
  Core references sample 1 changed from 528 to 2 unresolved positions with zero confirmed uses on both builds and stays
  excluded, with no claim that the removed candidates were safe.
- Not all qualifying cases sped up: PostHog local reference samples 2 and 3 stayed at 14 ms on both builds
  (`0.014 → 0.014 s`, ratios `0.999` and `1.005`), and peak commit memory rose on PostHog reference sample 1
  (`281 → 296 MB`) and Flutter references (`32 → 34 MB` median).
- Three single fresh-worktree reference pairs (`35.825 → 1.451 s`, `17.786 → 0.122 s`, `5.956 → 0.241 s`) are reported
  separately and do not establish a general 2× speedup.

See [Large public repositories on Windows](large-public-windows.md) for per-question reference breakdowns, CPU times,
full-repository versus nested app root comparisons, fresh-worktree observations, excluded cases, and full reproduction
instructions.

## Work on it

Rust comes from [rustup](https://rustup.rs); `rust-toolchain.toml` names the version. In this folder:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The first build compiles about 250 crates of others, most of them for `ty`, and fetches the repository of Ruff. Some paths
in it are too long for Windows, so say this there once: `git config --global core.longpaths true`.

A commit that changes Rust files formats and lints them when cargo is installed. The workflow
`code-tool.yml` checks all of it: a pull request on Linux and Windows, and main on macOS as well. For a change that
macOS could see differently, start it by hand on the branch: `gh workflow run code-tool.yml --ref <branch>`.

The checks build the program with `cargo build` like this one, and not as it is released: `cargo build --release` optimises
all crates together, and that takes much longer. The crates of others are always optimised, because the tests ask `ty`
and `tsrs` hundreds of times.

The allocator is written with raw pointers. Its tests also run in [Miri](https://github.com/rust-lang/miri), which
sees every access that Rust does not allow. `code-tool.yml` names the toolchain that it needs. The memory for small
blocks never goes back, and Miri must not take that for a mistake:

```sh
MIRIFLAGS=-Zmiri-ignore-leaks cargo +nightly miri test --package oma-code-memory
```

A few tests of TypeScript compare with its language server. They find `tsrs` as a program in the folder that
`OMA_CODE_TOOLS` names. This fetches it in the version that belongs to `oma-code`:

```sh
python3 check/check.py tools target/tools
OMA_CODE_TOOLS=$PWD/target/tools cargo test --workspace
```

Those of `oma-code-dart` need a Dart SDK, because a project is asked about with its own: the one that
`OMA_CODE_DART` names by the path of its `dart`, else that of `mise` or of the PATH.

[`check`](check/README.md) has 1,885 answers that are known, about six public repositories, and a script
that asks the program for them. The workflow `code-tool-known.yml` runs it on Linux and Windows, and
`check/expected.json` says what is not right yet. For a change of only one language's crate it leaves the others out,
and the name of its last job says which. The program as it is released is asked before a release.

In the same folder, `elsewhere.py` measures [what a change breaks in other files](check/README.md#what-breaks-in-other-files),
with real commits of public projects and what their own compilers say. It is started by hand, on a computer
that has the projects. `code-tool.yml` only tries whether it measures right.

The workflow `code-tool-compare.yml` asks who uses random declarations in TypeScript, and compares each answer
with the complete compiler. It also asks where random names are declared and what is wrong in random files, and
compares that with TypeScript's language server. For Python it compares each answer with one for which every place
goes to `ty`, in five projects, and fails only when the source does not explain a difference. It is started by hand
after a change to one of these engines, with a new seed each time.

The workflow `code-tool-dart.yml` compares the answers for Dart with those of its analyzer, in eight
repositories: what every name means, where declarations are used, or what is wrong in every file. The last one
also asks older versions of Dart, about a few files with difficult settings. It is started by hand after a change
to that engine, and for a new version of Dart.

The workflow `code-tool-clients.yml` lets the newest official client libraries for MCP, in JavaScript, Python
and Rust, talk to `oma-code mcp`. It is started by hand: after a change to the server, or when a library has a
new version.

`oma-code licenses` prints `oma-code/third-party-licenses.txt`: the licences of everything from others that is in
the program. `cargo-about` makes this file from `Cargo.lock`, `about.toml` says which licences are allowed, and
`code-tool.yml` fails when the file does not fit any more. This makes it again. When it says `Partial not found`
and the name of a crate, `about.toml` has to say where the text of that crate is.

```sh
cargo install --locked --version 0.9.3 --features cli --root target/tools cargo-about
cd oma-code
../target/tools/bin/cargo-about generate --locked --fail --output-file third-party-licenses.txt ../about.hbs
```

## Release

`oma-code` has a version of its own and releases of its own, like `oma-code-v0.1.0`, because the CLI is
released far more often. OMA fetches what `.agents/hooks/core/oma-code.json` names: one program for each system,
packed with `gzip`, with its address and hash. Nobody edits that file.

1. Raise `version` in `Cargo.toml`, run `cargo check` for `Cargo.lock`, and merge both.
2. Start the workflow "Release oma-code" on main. It builds the program for macOS, Linux and Windows (arm64 and
   x64), asks them the known questions about one repository for each language, and publishes them packed. Then it
   installs OMA's new file on each system and opens the pull request with that file. It stops when the installed
   program has another version, or cannot answer.
3. Compare the hashes and merge it. Users get the program with the next release of the CLI.

Started on another branch, the workflow builds the programs and asks them, and publishes nothing. Do that before a
change of the workflow is merged: `gh workflow run code-tool-release.yml --ref <branch>`.

The program for macOS on arm64 is built on a Mac with Intel, because GitHub has few others, and is not asked.
Only the job "Install on macos-latest" starts it, and nothing waits for that job. When GitHub had no machine
for it, try the program on such a Mac before the merge, in this folder:

```sh
gh release download oma-code-v0.3.1 --pattern oma-code-darwin-arm64.gz --dir target/arm64
gunzip target/arm64/oma-code-darwin-arm64.gz
program=$PWD/target/arm64/oma-code-darwin-arm64
chmod +x "$program"
codesign -dv "$program"
otool -L "$program"
"$program" --version
"$program" search 'oma-code mcp' .
uv run --with 'mcp<2' oma-code/scripts/mcp-client.py "$program" .
```

`codesign` has to say `Signature=adhoc`, because a Mac with arm64 ends a program without a signature, and
`otool` may only name libraries in `/usr/lib`. The last command asks over MCP and ends with `fine`.

`tsrs` is a part of the program. For another version of it, change `Cargo.toml`, and `check/tools.json` for the tests. Its
crates are made for the compiler alone and can change with every version, and only `oma-code-typescript` names them.

`ty` is a part of the program, too. For another version of it, take the commit of [Ruff](https://github.com/astral-sh/ruff) to
which the folder `ruff` of [`ty`](https://github.com/astral-sh/ty) leads at the tag of that version, and write it into
`Cargo.toml` and `oma-code-ty/Cargo.toml` in place of the old one. The version belongs into `VERSION` in
`oma-code-ty/src/lib.rs`. The crates are made for Ruff alone and can change with every version. Only this crate names them,
and `python.rs` in `oma-code-syntax` the parser. The known questions show whether the answers are the same.

`ty` keeps all that it knows in tables of [`salsa`](https://github.com/salsa-rs/salsa). That crate makes them for a program
that runs for days on every processor, and after one question most of their room is still empty. So `vendor/salsa` is a
copy with two smaller numbers, and `Cargo.toml` puts it in the place of the published crate. Nobody edits the copy:
`vendor/salsa.sh` makes it from that crate and `vendor/salsa.patch`, and CI makes it anew and compares. When `ty` needs
another version of `salsa`, a test of `oma-code-ty` fails and says so. Then the version belongs into `vendor/salsa.sh`, with
the `checksum` that it has in `Cargo.lock`. Without the patch the answers are the same and take more memory.

In `oma-code.json`, `linux-x64-musl` and `linux-arm64-musl` are Linux without glibc, such as Alpine. They get the same
program as `linux-x64` and `linux-arm64`.
