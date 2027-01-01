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

const VERSION = "7.1.1";

/** As the npm registry gives them for VERSION. */
const INTEGRITY: Record<string, string> = {
  tsrs: "sha512-bx1A5+8vwBFfs3ve6ZJ3pT5/A+yAipmPm0RddvA4Z7UMy20g+n6a7cW0cwYlEmR7OXBiI7qcysYBN5Bsc9XzbA==",
  "@tsrs/darwin-arm64":
    "sha512-MA5QdopyRsvOXRvTFrbfOqTFDRh25E4VNcLu1fJ2AZxUsKLdN6Mad7CDUJ/8OPPacfXkcY3+rz5lwh8Invlp3Q==",
  "@tsrs/darwin-x64":
    "sha512-6e1KBPLyCSFm892CkN53g8x0VaWuPTfmO3qx4iTTK0GIuWk9oV61cUq+5hFQH0EulUpnI/xNpkJkUBF8Jj8Adg==",
  "@tsrs/linux-x64-gnu":
    "sha512-VVP1KP20WGSSlNQWaliSjBIR0NS+QsZyYWLiZ45HKeCL5TzF15WSJrBjtU2/rQqBxbU7r2rjS+Jy+u1lzPctDA==",
  "@tsrs/linux-arm64-gnu":
    "sha512-kaSiV1Aa+1WjVyjNer7hswW4osHJ7BFHel78HXvBWOQykFgBrASb/nHDWI9JSNDGR+aAUHku7CzYmEbjt9L0xw==",
  "@tsrs/win32-x64":
    "sha512-E7Yn1uneD6meZr/1yXgzLNOuwIuMYmdElnxTm64+HpJj8ZpVxkjZKYoigtSFn0zTv7qveOx3j33VOgGrWPO0Tw==",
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
  "UndefinedKeyword",
  "QualifiedName",
  "ComputedPropertyName",
  "TypeParameter",
  "Parameter",
  "Decorator",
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
  "DeleteExpression",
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
  "JSDocLink",
  "JSDocLinkCode",
  "JSDocLinkPlain",
  "JSDocParameterTag",
  "JSDocPropertyTag",
  "JSDocSeeTag",
];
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

function kinds(files: Files): string {
  const bits = (n: number) => `Flags(1 << ${Math.log2(n)})`;
  return [
    HEADER,
    "use super::{Flags, Kind};",
    "",
    "/// The version that everything in this folder was read from.",
    `pub const VERSION: &str = "${VERSION}";`,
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
    "/// `TypeFlags` of the compiler.",
    "pub mod types {",
    "    use super::Flags;",
    "",
    ...constants(members(files, "typeFlags"), TYPE_FLAGS, "Flags", bits),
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
  ].join("\n");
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
