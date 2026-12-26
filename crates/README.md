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

## Rules

1. An answer is complete, or it says that it is not and names file, line and reason. An empty answer needs
   the same proof. Nothing is left out in silence.
2. Every started program ends with its question, also when the caller is killed. Memory and time are
   limited; reaching a limit is a refusal with that reason.
3. Files are read as they are on disk now. On a Mac the text of a small file that nobody has changed since Git looked
   at it comes out of Git's packs: it is the same, and to open the file would take longer. Lines and columns count from
   1, a column is one character. Paths are relative to the root of the project, with `/` on every system.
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

A language fills the trait `Engine` with `references`, `definition` and `diagnostics`. It gets a `Context`:

| | |
|---|---|
| `files()` | All files of the project. Also `*.d.ts` and `tsconfig.json` that Git ignores; `is_ignored(path)` tells |
| `unignored_files()` | The same without these. Nobody has to look into folders that Git ignores, and what was built can be most of a project |
| `scan(language, look)` | One pass over the texts of a language, several at once. Those in which `look` finds nothing do not stay in memory |
| `scan_files(files, look, keeps)` | A pass over selected files. Only texts whose result passes `keeps` are saved for later reads |
| `files_with(language, names)` | The files in which one of the names stands, and which |
| `read(path)` | A text, once for a question: every step sees the same one |
| `read_outside(path)` | The same for a file of a package or an SDK |
| `start(command, usual_mb)` | A program for this question, see below |
| `work(usual_mb)` | Memory for a compiler that works in this process, see below |
| `changed(files)` | Files written since the question began, for programs that read the disk themselves |
| `check()` | May the question go on? For long work of its own |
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
`Language::checking`.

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

`ty` is a part of `oma-code` and works in the process of the question, with a share from `work`. It gets the texts of the
project from the question, so each is read once, reads the installed packages by itself, and never writes. A mistake of
`ty` is an open place, and the question goes on. When a question is about errors, it gets the files that nobody asks about
without the bodies of most functions: `oma-code-ty/src/brief.rs` says which of them stay. Afterwards it says which files
it has read, and only their imports are looked through for those that can mean another module. `ty` keeps whatever it has
worked out, so before the process comes near its limit of memory an empty `ty` takes over and goes on with the places that
are left. The types of Python that it brings along are in the program, and a file of them that an answer names has to be on
the disk: it is written to `oma-code-<user>/types/<version>` in the temporary folder, and has the same path in every answer.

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

The question has a stack of 512 MB, as much as `tsrs` gives its own threads, because a compiler goes some calls deeper for
each level of the code. When the stack is full all the same, the process ends, and `mcp` answers that and how. A panic of the
compiler is the failure of one question to it, and the answer names the place.

Its library is a part of `oma-code`, too. When an answer names a place there, the file is written to
`oma-code-<user>/typescript/<version>` in the temporary folder, where somebody can open it. When it cannot be written, the
answer has the line and its text all the same, and says why the file is missing.

## Ask it

```sh
oma-code references src/cart.ts Cart/total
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

A reply is text. Its first line says whether it is complete, and what could not be decided comes before the
rest. The reason stands once in a file, above the places that have it:

```
INCOMPLETE: 1 use in 1 file. 1 place could not be decided and can belong to the answer. Look at it:

shop/report.py, the type of `order` is not known:
9:18:     return order.total()

Found:

shop/report.py
5:18:     return order.total()
```

It has at most 32,000 bytes, because hosts cut off what is longer and do not say so. What does not fit is
counted, and the reply is called incomplete.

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

One to `references` can have a `note`, which names what the uses are of when the question does not say it. In a
pattern, `{ title }` in TypeScript and `:final title` in Dart take a property and make a variable, and `item.title`
in TypeScript can be a property of each class that `item` can be. The answer then has the uses of all of them, up
to 8. In the text the note stands in the first line.

An incomplete reply has no `result`, so it cannot be taken for the whole by mistake. An unknown field in a
question is an error.

## Errors in TypeScript and JavaScript

A project decides what is wrong in its files. A file belongs to the nearest `tsconfig.json` or `jsconfig.json` that
contains it, or to one that this config names in `references`. When no config contains the file, it is checked by
itself, with the options of the nearest one. When there is no config at all, the options are those that an editor
uses.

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

## What a key means in TypeScript

In `const cart: Cart = freeze({ total: 1 })` the compiler makes a type from the object itself, so for it the key is the
only declaration of `total`. An answer goes by what the calls around the object take, like `C extends Cart`, and by what
is expected of their result. The key is a use when the compiler refuses the object as soon as nothing but the property
gets another name. The key is open when the compiler can take the object all the same:

- the property can be missing, and the object has others of the same type
- something like `...cart` stands in the object, too
- the function has several forms, or it takes other types beside this one, as in `Cart | object`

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

- `definition` in TypeScript: what other files add to a type with `declare module "./cart" { interface Cart { … } }`,
  when the place leads to a declaration without them. They are looked for only when a type on the way asks for all that
  the cart has, as in `Cart extends { total: number } ? Full : Empty`. So the answer for `Cart` itself has only the
  declaration in `./cart`, and one more form of a function, or a member that hides the one of a base, does not count.
- `definition` and `references` in TypeScript: what an installed package adds to a type of another package, and what a
  file adds to a module as a whole. Such a type can choose something else because of it, and then a member behind it
  belongs to another type.
- `references` in TypeScript: what a name means in a second project. When several projects have the same file, the one
  whose config is nearest to it says what the names in it mean. Others are asked about an import only when several files
  have a `declare module "*.png"` for it, and about members only when few files show that another file adds to a type on
  the way, and that this one belongs to some of these projects and not to all. What files add to a type of the standard
  library, like `Window`, does not count for that.
- `references` in TypeScript: who else describes a module. When a package has a `declare module "*.png"`, too, as Vite and
  Next.js do, or another file has the same `declare module "cart"` without a star, the compiler can take that for an
  import. The answer counts the import as a use all the same.
- `references` in TypeScript: a name that stands in a text. Neither `pick(cart, "total")`, `"total" in cart`,
  `Pick<Cart, "total">` and `const key: keyof Cart = "total"` count, nor `cart[key]` with such a key, nor the keys of
  `Record<keyof Cart, string>` and of a mock like `vi.mock("./cart", () => ({ total: … }))`. The language server leaves
  them out, too. `cart["total"]` and `Cart["total"]` do count. The same goes for whoever gets a whole module and takes a
  named export out of it, like a router with `lazy: () => import("./cart")`. Only a default export is named there.
- `references` in TypeScript: which signature a call takes, when the function has several and nobody knows the type of an
  argument, because a package is not there. The compiler takes the first one that fits. So `make(one).total` can belong
  to a cart, although the answer says that it belongs to what the first signature gives back.
- `diagnostics` in TypeScript: packages that change a type for the whole project, when only other packages import
  them. `@types/node` does that with `setTimeout`. What the files of the project import themselves is loaded, and the
  packages behind it are searched only when a name is missing.
- `definition` and `references` in Python: the members of the lower class when a value can belong to a class or to one
  made from it. `cart = Order() if new else Cart()` is only a `Cart` for `ty`, so `cart.total` counts as that of `Cart`.
- Everything about an import in Python: what other files than [these](#which-module-an-import-means-in-python) have done
  to `sys.path` before, such as a program that puts a folder in front and then imports this file, or a file that an
  imported one imports. The import counts as if nobody had done it, so it leads to another file with the name when the
  project has one.
- `references` in Dart: a use on a value of type `dynamic`, when only a program of somebody else can have both files.
  What the programs of the project can have is said by its `pubspec.yaml` files and its imports. Those of others count
  when both packages can be published, and not when one of them says `publish_to: none` or has no version.
- Everything on a Mac: that a program has changed a text at the checkout (`filter` in `.gitattributes`), when it kept the
  size of the text, and nobody has checked the file out again since the rule for it is gone. As long as the rule is there,
  such a file is opened.

## Benchmark (`oma-code 0.2.3`)

The benchmark has **661** questions across multiple repositories in TypeScript (229), Python (224) and Dart
(208), split into seven categories: `references` (331), `references (no use)` (68), `definition` (49),
`definition (many)` (all 49 asked together), `outline` (57), `diagnostics` (69) and `live` edits (87). The
prototype is an unreleased trial version of `oma-code` itself, written in Python with small C++ and
JavaScript helpers to test the design before `oma-code` was written in Rust; nobody can install it, and it
is not another product. Comparisons with it show how `oma-code` changed and say nothing about other tools,
as no other tool has answered these 661 questions. On 25 December 2026, `oma-code 0.2.2` and the prototype
ran on them blind: `0.2.2` got 636 right (96.2%) and the prototype got 640 (2 wrong and 15 silent).
Afterwards the causes of what `0.2.2` missed were inspected and repaired in `0.2.3`, and on 26 December
`0.2.3` answered the same 661 questions, getting 657 right (99.4%). The 657 result shows that those repairs
work on known questions and is not a blind comparison against the prototype's 640.

### Accuracy

`oma-code 0.2.3` answered **657 of 661 (99.4%)** right (up from 636/661 in `0.2.2` with no regressions),
called no wrong or silently incomplete answer complete, and got **49 of 49** batched `definition (many)`
questions right.

| Language | Asked | Right | Wrong | Silent | Open | Refused |
|---|---:|---:|---:|---:|---:|---:|
| TypeScript | 229 | 227 (99.1%) | 0 | 0 | 2 | 0 |
| Python | 224 | 223 (99.6%) | 0 | 0 | 0 | 1 |
| Dart | 208 | 207 (99.5%) | 0 | 0 | 0 | 1 |
| **Total** | **661** | **657 (99.4%)** | **0** | **0** | **2** | **2** |

The 4 other answers were:

- **2 `open`** (TypeScript `references`): all 6 missing places were named in `open` with `why: "undecided"`.
- **2 `refused`**: 1 Python `references` question exceeding the 1,000 MB per-query memory ceiling (also
  refused by the prototype) and 1 Dart `diagnostics` question in a package with an uninstalled dependency
  (`notInstalled`).

Naming all 6 missing places in `open` does not mean every `open` entry is a real gap: **125 of the 657**
right answers also name places in `open` when nothing is missing (**76 of 227** in TypeScript,
**23 of 223** in Python, **26 of 207** in Dart). On the other side, seven cases are still left out without
being named in `open`; see [What an answer does not promise](#what-an-answer-does-not-promise).

### Speed and memory

Measured in 3 interleaved rounds against the prototype (one question at a time, alternating start order).
Ratios are per-question medians (`oma-code 0.2.3 / prototype`; lower is better). Resident memory between
questions is **0 MB** because no daemon stays running. The gain in time comes from Dart (0.56x); in
TypeScript `0.2.3` needs more than the prototype (1.08x time, 1.34x memory), and in Python about the same
(1.04x time, 1.09x memory).

| Language | Questions | Wall time p50 (p95) | Time ratio | Peak RSS p50 (p95) | Memory ratio | Instructions ratio (with client) |
|---|---:|---:|---:|---:|---:|---:|
| TypeScript | 229 | 52 ms (1,218 ms) | 1.08x | 78 MB (800 MB) | 1.34x | 1.04x |
| Python | 223 | 101 ms (757 ms) | 1.04x | 35 MB (247 MB) | 1.09x | 1.00x |
| Dart | 207 | 93 ms (3,741 ms) | 0.56x | 26 MB (329 MB) | 0.38x | 0.67x |
| **All** | **659** | **89 ms (1,446 ms)** | **0.94x** | **35 MB (613 MB)** | **1.05x** | **0.91x** |

- **Overall vs prototype**: median wall time **89 ms** vs 116 ms (**0.94x**, IQR 0.61–1.24), median peak RSS
  **35 MB** vs 42 MB (**1.05x**, IQR 0.43–1.32), and **0.91x** CPU instructions when counting the prototype's
  Python client (1.10x server-only).
- **Outliers and outlines**: worst-case TypeScript latency dropped from 13.7 s (`0.2.2`) to **2.52 s** (below
  the prototype's 5.07 s). `outline` queries take 10–12 ms vs 0–2 ms for the prototype because `oma-code`
  spawns a fresh CLI process per call instead of keeping tree-sitter in-process.
- **Note on `659` vs `653`**: the 659 total includes 6 Dart `diagnostics` questions refused by the frozen
  prototype; restricting strictly to the 653 questions answered by both yields the same ratios (0.94x time,
  1.05x memory, 0.91x instructions; median 87 vs 114 ms and 35 vs 39 MB).

### Conditions

- **Hardware and OS**: Apple M5 Pro, 24 GB RAM, macOS (`arm64`).
- **Program and compilers**: `oma-code 0.2.3` with bundled `tsc 7.0.2` and `ty 1.5.0`, plus Dart SDK `3.14.3`.
- **Caches and aggregation**: the `0.2.3` grading run (`JOBS=3`, 3m 30s) started with an empty Dart cache;
  interleaved timing ran with warm Dart caches on both sides, taking the fastest wall time and median peak
  RSS / instructions across 3 rounds.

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

The workflow `code-tool-compare.yml` asks who uses random declarations in TypeScript, and compares each answer
with the complete compiler. It also asks where random names are declared and what is wrong in random files, and
compares that with TypeScript's language server. It is started by hand after a change to that engine, with a new
seed each time.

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
`oma-code-ty/Cargo.toml` in place of the old one. The version belongs into `VERSION` in `oma-code-ty/src/lib.rs`. The
crates are made for Ruff alone and can change with every version, and only this crate names them. The known questions show
whether the answers are the same.

In `oma-code.json`, `linux-x64-musl` and `linux-arm64-musl` are Linux without glibc, such as Alpine. They get the same
program as `linux-x64` and `linux-arm64`.
