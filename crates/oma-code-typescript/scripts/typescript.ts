#!/usr/bin/env bun
/**
 * The pinned compiler of TypeScript, which is `tsrs`: what this crate takes
 * from it, and the program its tests run with.
 *
 *   bun crates/oma-code-typescript/scripts/typescript.ts
 *       writes src/pinned/kinds.rs and src/pinned/library.txt
 *   bun crates/oma-code-typescript/scripts/typescript.ts --check
 *       fails when the committed files are not what the pinned version gives
 *   bun crates/oma-code-typescript/scripts/typescript.ts --compiler <folder>
 *       unpacks the compiler of this platform there and prints the path of `tsrs`
 *
 * To move to another version, change VERSION and INTEGRITY, run the script and
 * then the tests of the crate: they run with that compiler and compare. The
 * packages are only read, nothing of them is executed here.
 */
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { gunzipSync } from "node:zlib";

const VERSION = "7.1.0";

/** As the npm registry gives them for VERSION. */
const INTEGRITY: Record<string, string> = {
  tsrs: "sha512-6jCusprYTL125HEU/mbIkbNgGSz7WUCS5Hc6hWdRMffyNhJLOp/C0g83wl6To6woL+zIc7PKpHbMWSkQU+1DFA==",
  "@tsrs/darwin-arm64":
    "sha512-n+Wyajwi6dKXjlyUS7Qh3LVUbJTgUEi1y6C+/s0hMt+zzq/E5F0gtqC8WhUHbxhJeYFR7XFD3TzZVO/hC6n3Qg==",
  "@tsrs/darwin-x64":
    "sha512-wN2Rc18yxrbfIg6GEultdmr7pGNlQYFUElk/5vpqJ0lhfjgb0oUhKHlucjLkDlhP85KoNuU6ZhSBTAyi5qQB4g==",
  "@tsrs/linux-x64-gnu":
    "sha512-V7kG7ZCcySzxBL5pGMbUhJjCkKvWqWLsnLijMHaaXMxTRl233RS2uezDWQEQPfn+fBtPSXDMCDmifLVh9G0Tvg==",
  "@tsrs/linux-arm64-gnu":
    "sha512-/Ej76GLto1RIHJsQIKnkCqis0aIVi6BK0Y5WE+ZOAXCTlHiOOZFoQJP4BelIF5hM3wcO430xw/SkemjiuILPJw==",
  "@tsrs/win32-x64":
    "sha512-t8CVwCVu05ytGwcYdUv488VlPK/bOIiyO/6M/HCXVrW6vB/g8Yu2V82tpiqDzrOwb3C3BcCkEHTcIUFJfvgnKQ==",
};

/** The library is the same text in the package of every platform. */
const LIBRARY = "@tsrs/linux-x64-gnu";

/**
 * Syntax kinds that the crate asks for. The Rust compiler says when one is
 * missing here, and when one is no longer used.
 */
const KINDS = [
  "Unknown",
  "SourceFile",
  "Identifier",
  "PrivateIdentifier",
  "NumericLiteral",
  "StringLiteral",
  "NoSubstitutionTemplateLiteral",
  "EqualsToken",
  "CommaToken",
  "AmpersandAmpersandToken",
  "BarBarToken",
  "QuestionQuestionToken",
  "AmpersandAmpersandEqualsToken",
  "BarBarEqualsToken",
  "QuestionQuestionEqualsToken",
  "EqualsEqualsToken",
  "EqualsEqualsEqualsToken",
  "ExclamationEqualsToken",
  "ExclamationEqualsEqualsToken",
  "DeclareKeyword",
  "DefaultKeyword",
  "ExportKeyword",
  "PrivateKeyword",
  "StaticKeyword",
  "SuperKeyword",
  "ImportKeyword",
  "InKeyword",
  "InstanceOfKeyword",
  "NullKeyword",
  "ThisKeyword",
  "AnyKeyword",
  "NeverKeyword",
  "StringKeyword",
  "QualifiedName",
  "ComputedPropertyName",
  "TypeParameter",
  "Parameter",
  "PropertySignature",
  "PropertyDeclaration",
  "MethodSignature",
  "MethodDeclaration",
  "ClassStaticBlockDeclaration",
  "Constructor",
  "GetAccessor",
  "SetAccessor",
  "CallSignature",
  "ConstructSignature",
  "IndexSignature",
  "TypePredicate",
  "TypeReference",
  "FunctionType",
  "ConstructorType",
  "TypeLiteral",
  "ConditionalType",
  "MappedType",
  "TypeOperator",
  "TypeQuery",
  "IndexedAccessType",
  "IntersectionType",
  "ArrayType",
  "TupleType",
  "InferType",
  "ThisType",
  "UnionType",
  "ParenthesizedType",
  "LiteralType",
  "NamedTupleMember",
  "ImportType",
  "ObjectBindingPattern",
  "ArrayBindingPattern",
  "BindingElement",
  "ArrayLiteralExpression",
  "ObjectLiteralExpression",
  "PropertyAccessExpression",
  "ElementAccessExpression",
  "CallExpression",
  "NewExpression",
  "TaggedTemplateExpression",
  "TypeAssertionExpression",
  "ParenthesizedExpression",
  "FunctionExpression",
  "ArrowFunction",
  "TypeOfExpression",
  "VoidExpression",
  "AwaitExpression",
  "PrefixUnaryExpression",
  "BinaryExpression",
  "ConditionalExpression",
  "TemplateExpression",
  "YieldExpression",
  "SpreadElement",
  "ClassExpression",
  "AsExpression",
  "NonNullExpression",
  "SatisfiesExpression",
  "MetaProperty",
  "TemplateSpan",
  "Block",
  "ExpressionStatement",
  "ExpressionWithTypeArguments",
  "IfStatement",
  "DoStatement",
  "WhileStatement",
  "ForStatement",
  "ForInStatement",
  "ForOfStatement",
  "ContinueStatement",
  "BreakStatement",
  "ReturnStatement",
  "LabeledStatement",
  "TryStatement",
  "CaseBlock",
  "VariableDeclaration",
  "VariableDeclarationList",
  "FunctionDeclaration",
  "ClassDeclaration",
  "InterfaceDeclaration",
  "TypeAliasDeclaration",
  "JSTypeAliasDeclaration",
  "EnumDeclaration",
  "ModuleDeclaration",
  "ModuleBlock",
  "ImportEqualsDeclaration",
  "ExternalModuleReference",
  "ImportDeclaration",
  "JSImportDeclaration",
  "ImportSpecifier",
  "ImportClause",
  "NamespaceImport",
  "ExportAssignment",
  "ExportDeclaration",
  "ExportSpecifier",
  "NamespaceExport",
  "HeritageClause",
  "JsxElement",
  "JsxSelfClosingElement",
  "JsxOpeningElement",
  "JsxClosingElement",
  "JsxFragment",
  "JsxAttribute",
  "JsxAttributes",
  "JsxSpreadAttribute",
  "JsxExpression",
  "CaseClause",
  "DefaultClause",
  "PropertyAssignment",
  "ShorthandPropertyAssignment",
  "SpreadAssignment",
  "EnumMember",
  "JSDoc",
  "JSDocParameterTag",
  "JSDocPropertyTag",
];
/** Children that it asks for by what they are to their node. */
const PARTS = [
  "name",
  "type",
  "initializer",
  "body",
  "modifiers",
  "expression",
  "arguments",
  "left",
  "operatorToken",
  "right",
  "argumentExpression",
  "objectType",
  "indexType",
  "propertyName",
  "parameterName",
  "moduleSpecifier",
  "moduleReference",
  "attributes",
  "openingElement",
  "tagName",
  "tag",
  "typeArguments",
  "condition",
  "dotDotDotToken",
  "questionDotToken",
  "label",
  "asteriskToken",
  "constraint",
  "defaultType",
  "nameType",
  "trueType",
  "falseType",
];
const NODE_FLAGS = ["ThisNodeOrAnySubNodesHasError"];
const TYPE_FLAGS = [
  "Any",
  "Unknown",
  "Undefined",
  "Null",
  "String",
  "Number",
  "Boolean",
  "ESSymbol",
  "Never",
  "TypeParameter",
  "Object",
  "Index",
  "Union",
  "Intersection",
];
const OBJECT_FLAGS = ["Class", "Interface", "Reference"];
const SYMBOL_FLAGS = ["TypeAlias", "Alias", "Optional", "Transient"];
const CHECK_FLAGS = ["Instantiated"];

const PINNED = join(import.meta.dir, "..", "src", "pinned");
const HEADER = `// Written by scripts/typescript.ts from tsrs ${VERSION}. Do not edit.\n`;

type Files = Map<string, Buffer>;

/** What stands at an address, when it is what INTEGRITY says for this name. */
async function fetched(url: string, name: string): Promise<Buffer> {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
  const body = Buffer.from(await answer.arrayBuffer());
  const found = `sha512-${createHash("sha512").update(body).digest("base64")}`;
  if (found !== INTEGRITY[name])
    throw new Error(`${url} is ${found}, not ${INTEGRITY[name]}`);
  return body;
}

/** The files of an npm package, by their path in it. */
async function unpacked(name: string): Promise<Files> {
  if (!INTEGRITY[name])
    throw new Error(`no pinned package for this platform: ${name}`);
  const url = `https://registry.npmjs.org/${name}/-/${basename(name)}-${VERSION}.tgz`;
  const files: Files = new Map();
  const tar = gunzipSync(await fetched(url, name));
  const text = (from: number, length: number) =>
    tar.toString("utf8", from, from + length).replace(/\0.*$/s, "");
  for (let at = 0; at + 512 <= tar.length && tar[at] !== 0; ) {
    const size = Number.parseInt(text(at + 124, 12).trim(), 8);
    const folder = text(at + 345, 155);
    const path = (folder ? `${folder}/` : "") + text(at, 100);
    if (text(at + 156, 1) === "0") {
      files.set(
        path.replace(/^package\//, ""),
        tar.subarray(at + 512, at + 512 + size),
      );
    }
    at += 512 + Math.ceil(size / 512) * 512;
  }
  return files;
}

function read(files: Files, path: string): string {
  const found = files.get(path);
  if (!found) throw new Error(`${path} is not in the package`);
  return found.toString("utf8");
}

/** `{name: number}` of an enum as the package ships it. */
function members(files: Files, file: string): Map<string, number> {
  const text = read(files, `enums/${file}.js`);
  const found = text.matchAll(/\[\w+\["(\w+)"\] = (-?\d+)\] = "\1";/g);
  return new Map(
    [...found].map(([, name, value]) => [name as string, Number(value) >>> 0]),
  );
}

/** `PropertyAccessExpression` as `PROPERTY_ACCESS_EXPRESSION`, `JSDocLink` as `JS_DOC_LINK`. */
function constant(name: string): string {
  return name
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/([A-Z])([A-Z][a-z])/g, "$1_$2")
    .toUpperCase();
}

function constants(
  all: Map<string, number>,
  wanted: string[],
  type: string,
  value: (n: number) => string,
) {
  return wanted.map((name) => {
    const number = all.get(name);
    if (number === undefined) throw new Error(`tsrs ${VERSION} has no ${name}`);
    return `    pub const ${constant(name)}: ${type} = ${value(number)};`;
  });
}

/** `propertyName` as `PropertyName`. */
function variant(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1);
}

function kinds(files: Files): string {
  const encoding = read(files, "dist/api/node/protocol.js").match(
    /PROTOCOL_VERSION = (\d+)/,
  )?.[1];
  if (!encoding)
    throw new Error("the version of the encoded tree is not where it was");
  const bits = (n: number) => `Flags(1 << ${Math.log2(n)})`;
  return [
    HEADER,
    "use super::{Flags, Kind};",
    "",
    "/// The version that everything in this folder was read from.",
    `pub const VERSION: &str = "${VERSION}";`,
    "",
    "/// The version of the encoding in which the compiler hands out a syntax tree.",
    `pub const ENCODING: u8 = ${encoding};`,
    "",
    "impl Kind {",
    ...constants(
      members(files, "syntaxKind"),
      KINDS,
      "Kind",
      (n) => `Kind(${n})`,
    ),
    "}",
    "",
    "/// `NodeFlags` of the compiler.",
    "pub mod nodes {",
    "    use super::Flags;",
    "",
    ...constants(members(files, "nodeFlags"), NODE_FLAGS, "Flags", bits),
    "}",
    "",
    "/// `TypeFlags` of the compiler.",
    "pub mod types {",
    "    use super::Flags;",
    "",
    ...constants(members(files, "typeFlags"), TYPE_FLAGS, "Flags", bits),
    "}",
    "",
    "/// `ObjectFlags` of the compiler.",
    "pub mod objects {",
    "    use super::Flags;",
    "",
    ...constants(members(files, "objectFlags"), OBJECT_FLAGS, "Flags", bits),
    "}",
    "",
    "/// `SymbolFlags` of the compiler.",
    "pub mod symbols {",
    "    use super::Flags;",
    "",
    ...constants(members(files, "symbolFlags"), SYMBOL_FLAGS, "Flags", bits),
    "}",
    "",
    "/// `CheckFlags` of the compiler: what else it says about a symbol that it has made.",
    "pub mod checks {",
    "    use super::Flags;",
    "",
    ...constants(members(files, "checkFlags"), CHECK_FLAGS, "Flags", bits),
    "}",
    "",
    "/// What a child is to its node.",
    "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
    "pub enum Part {",
    ...PARTS.map((part) => `    ${variant(part)},`),
    "}",
    "",
    "/// Which of the children that a node of this kind can have is this one? They stand in the tree in this",
    "/// order, and a bit for each says whether the node has it.",
    "pub fn place(kind: Kind, part: Part) -> Option<u32> {",
    "    Some(match (part, kind.0) {",
    ...places(files),
    "        _ => return None,",
    "    })",
    "}",
    "",
  ].join("\n");
}

/** Where each of PARTS stands among the children of a node, by the kind of the node. */
function places(files: Files): string[] {
  const all = members(files, "syntaxKind");
  const text = read(files, "dist/api/node/protocol.generated.js");
  const table = text.slice(
    text.indexOf("childProperties = {"),
    text.indexOf("};"),
  );
  const rows = [...table.matchAll(/\[SyntaxKind\.(\w+)\]: \[([^\]]*)\]/g)].map(
    ([, kind = "", names = ""]) => ({
      kind: all.get(kind),
      names: [...names.matchAll(/"(\w+)"/g)].map(([, name]) => name),
    }),
  );
  if (rows.length < 100)
    throw new Error("the table of the child properties is not where it was");
  return PARTS.flatMap((part) => {
    const kinds = Map.groupBy(
      rows.filter((row) => row.names.includes(part)),
      (row) => row.names.indexOf(part),
    );
    if (kinds.size === 0)
      throw new Error(`tsrs ${VERSION} has no child ${part}`);
    return [...kinds]
      .sort(([a], [b]) => a - b)
      .map(
        ([place, rows]) =>
          `(Part::${variant(part)}, ${rows.map((row) => row.kind).join(" | ")}) => ${place},`,
      );
  });
}

/** The same text as `cargo fmt` leaves it. */
async function formatted(text: string): Promise<string> {
  const run = Bun.spawn(["rustfmt", "--edition", "2024"], {
    stdin: new Blob([text]),
    stdout: "pipe",
  });
  const out = await new Response(run.stdout).text();
  if ((await run.exited) !== 0) throw new Error("rustfmt failed");
  return out;
}

/**
 * Every name that the library of the language and of the browser declares. A
 * `=` in front marks a type that no type of a project can pass through, like
 * AbortSignal: neither it nor a member of it is generic, nor is anything that it
 * is built on. `addEventListener<K extends keyof ...>` takes only names, so it
 * does not count as generic.
 */
function library(files: Files): string {
  const names = new Set<string>();
  const plain = new Set<string>();
  const carrying = new Set<string>();
  const above = new Map<string, Set<string>>();
  for (const [path, body] of files) {
    if (!/^lib\..*\.d\.ts$/.test(path)) continue;
    const text = body.toString("utf8");
    for (const [, name] of text.matchAll(
      /^(?:declare\s+)?(?:interface|var|let|const|type|class|function|namespace|enum)\s+([\w$]+)/gm,
    )) {
      names.add(name as string);
    }
    for (const [
      ,
      name = "",
      parameters,
      bases = "",
      inside = "",
    ] of text.matchAll(
      /^(?:declare\s+)?interface\s+([\w$]+)\s*(<)?([^{]*)\{(.*?)^\}/gms,
    )) {
      const generic =
        /^\s+(?:readonly\s+|new\s*)?[\w$"[\].]*\??<(?![^>]*\bextends keyof\b)/m.test(
          inside,
        );
      (parameters || generic ? carrying : plain).add(name);
      const on = above.get(name) ?? new Set();
      above.set(name, on);
      const after = bases.split("extends").slice(1).join("extends");
      for (const base of after.match(/[\w$]+/g) ?? []) on.add(base);
    }
    for (const [, name = "", parameters] of text.matchAll(
      /^(?:declare\s+)?type\s+([\w$]+)\s*(<)?/gm,
    )) {
      (parameters ? carrying : plain).add(name);
    }
  }
  for (let before = -1; before !== carrying.size; ) {
    before = carrying.size;
    for (const [name, bases] of above) {
      if ([...bases].some((base) => carrying.has(base))) carrying.add(name);
    }
  }
  const sorted = [...names].sort();
  return `${sorted.map((name) => (plain.has(name) && !carrying.has(name) ? `=${name}` : name)).join("\n")}\n`;
}

async function program(folder: string): Promise<string> {
  const libc = process.platform === "linux" ? "-gnu" : "";
  const files = await unpacked(
    `@tsrs/${process.platform}-${process.arch}${libc}`,
  );
  await mkdir(folder, { recursive: true });
  let tsrs = "";
  for (const [path, body] of files) {
    const runs = /^tsrs(\.exe)?$/.test(path);
    if (!runs && !/^lib\.[\w.]+\.ts$|^(LICENSE|NOTICE)/.test(path)) continue;
    const to = join(folder, path);
    await writeFile(to, body, { mode: runs ? 0o755 : 0o644 });
    if (runs) tsrs = to;
  }
  if (!tsrs) throw new Error("the package has no tsrs");
  return tsrs;
}

const [command, folder] = process.argv.slice(2);
if (command === "--compiler" && folder) {
  console.log(await program(folder));
} else {
  const compiler = await unpacked("tsrs");
  const written: [string, string][] = [
    ["kinds.rs", await formatted(kinds(compiler))],
    ["library.txt", library(await unpacked(LIBRARY))],
  ];
  for (const [name, text] of written) {
    const path = join(PINNED, name);
    if (command !== "--check") {
      await writeFile(path, text);
    } else if ((await readFile(path, "utf8")) !== text) {
      console.error(
        `${path} is not what tsrs ${VERSION} gives; run scripts/typescript.ts`,
      );
      process.exitCode = 1;
    }
  }
}
