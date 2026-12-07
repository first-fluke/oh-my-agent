import { createRequire } from "node:module";
import type { TestSmellFinding } from "./test-smells.js";

/**
 * Static test-smell rules for JS/TS test files, parsed with oxc-parser.
 * Nothing is executed and no type information is used, so every rule is
 * limited to what the syntax alone proves:
 *
 * JS001  no assertion: a test whose body has no called matcher, assert call,
 *        assertion helper, or throw. A title or comment saying "smoke" /
 *        "does not throw" marks a deliberate runs-without-raising test.
 * JS002  focused test (`.only`, `fit`, `fdescribe`): the rest of the file
 *        silently stops running.
 * JS003  skipped test (`.skip`, `xit`, `xdescribe`, `skipIf(true)`).
 * JS004  duplicate test title among sibling tests.
 * JS005  duplicate setup/teardown hook in one scope.
 * JS006  floating promise: `expect(...).resolves/.rejects`, `expect.poll`,
 *        or a call to an async function declared in the file, used as a
 *        statement without await/return.
 * JS007  tautological assertion: every operand is a literal, or a value is
 *        compared with itself.
 *
 * A deliberate exception takes `// test-smell: ignore[JS00N] <reason>` on the
 * reported line or the line above it.
 */
export const JS_TEST_SMELL_RULES: Readonly<Record<string, string>> = {
  JS001: "no assertion",
  JS002: "focused test",
  JS003: "skipped test",
  JS004: "duplicate test title",
  JS005: "duplicate hook",
  JS006: "floating promise",
  JS007: "tautological assertion",
};

type AstNode = {
  type: string;
  start: number;
  end: number;
  [key: string]: unknown;
};

interface ParsedSource {
  program: AstNode;
  comments: { value: string; start: number; end: number }[];
  errors: { severity: string; message: string }[];
}

interface OxcParser {
  parseSync(
    filename: string,
    source: string,
    options?: Record<string, unknown>,
  ): ParsedSource;
}

let parser: OxcParser | null | undefined;

/**
 * oxc-parser is a native module kept out of the bundle (`--external`). Load it
 * on first use so CLI startup never pays for it, and so a platform without a
 * prebuilt binding degrades to an unchecked file instead of a crash.
 */
export function loadOxcParser(): OxcParser | null {
  if (parser === undefined) {
    try {
      parser = createRequire(import.meta.url)("oxc-parser") as OxcParser;
    } catch {
      parser = null;
    }
  }
  return parser;
}

// Only the names every runner shares. `suite`, `context`, and `specify` are
// also ordinary variable names (`context.skip()` is Vitest's runtime skip).
const TEST_FUNCTIONS = new Set(["it", "test", "fit", "xit", "xtest"]);
const SUITE_FUNCTIONS = new Set(["describe", "fdescribe", "xdescribe"]);
const FOCUSED_ALIASES = new Set(["fit", "fdescribe"]);
const SKIPPED_ALIASES = new Set(["xit", "xtest", "xdescribe"]);
const HOOKS = new Set(["beforeAll", "beforeEach", "afterAll", "afterEach"]);
/** `it.each(table)` and friends return the function that registers the test. */
const FACTORY_MODIFIERS = new Set(["each", "for", "skipIf", "runIf", "extend"]);

const ASSERTION_NAME = /^(?:assert|expect|verify)(?:[A-Z_]\w*)?$|^should$/;
const SMOKE =
  /\bsmoke\b|\b(?:does|do|must|should|will|can)(?: ?not|n't) (?:throw|crash|reject)|\bwithout (?:throwing|crashing|error)|\bnever throws?\b|\bno (?:error|exception)s?\b|예외 없이|오류 없이/i;
const IGNORE = /test-smell:\s*ignore\[([A-Z0-9, ]+)\]/;

const LITERAL_MATCHERS = new Set([
  "toBe",
  "toEqual",
  "toStrictEqual",
  "toBeTruthy",
  "toBeFalsy",
  "toBeDefined",
  "toBeUndefined",
  "toBeNull",
  "toBeNaN",
  "toBeGreaterThan",
  "toBeGreaterThanOrEqual",
  "toBeLessThan",
  "toBeLessThanOrEqual",
  "toBeCloseTo",
  "toContain",
  "toHaveLength",
  "toMatch",
  "toBeTypeOf",
]);
const SELF_COMPARE_MATCHERS = new Set([
  "toBe",
  "toEqual",
  "toStrictEqual",
  "toMatchObject",
]);
const ASSERT_COMPARISONS = new Set([
  "equal",
  "strictEqual",
  "deepEqual",
  "deepStrictEqual",
]);

function isNode(value: unknown): value is AstNode {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as AstNode).type === "string"
  );
}

function children(node: AstNode): AstNode[] {
  const out: AstNode[] = [];
  for (const key in node) {
    const value = node[key];
    if (Array.isArray(value)) {
      for (const item of value) if (isNode(item)) out.push(item);
    } else if (isNode(value)) out.push(value);
  }
  return out;
}

function walk(node: AstNode, visit: (node: AstNode) => void): void {
  visit(node);
  for (const child of children(node)) walk(child, visit);
}

function isFunction(node: unknown): node is AstNode {
  return (
    isNode(node) &&
    (node.type === "ArrowFunctionExpression" ||
      node.type === "FunctionExpression" ||
      node.type === "FunctionDeclaration")
  );
}

interface Chain {
  /** Identifier the callee expression starts from (`it` in `it.skip.each`). */
  root: string;
  /** Property names applied after the root, in source order. */
  members: string[];
}

/** Unwind `a.b(c).d\`e\`` into its root identifier and member names. */
function calleeChain(callee: unknown): Chain | null {
  const members: string[] = [];
  let node = callee;
  while (isNode(node)) {
    if (node.type === "Identifier")
      return { root: node.name as string, members: members.reverse() };
    if (node.type === "MemberExpression") {
      const property = node.property;
      if (!isNode(property)) return null;
      if (!node.computed && property.type === "Identifier")
        members.push(property.name as string);
      else if (
        property.type === "Literal" &&
        typeof property.value === "string"
      )
        members.push(property.value);
      else return null;
      node = node.object;
    } else if (node.type === "CallExpression") node = node.callee;
    else if (node.type === "TaggedTemplateExpression") node = node.tag;
    else if (
      node.type === "TSNonNullExpression" ||
      node.type === "TSAsExpression" ||
      node.type === "ParenthesizedExpression" ||
      node.type === "ChainExpression" ||
      node.type === "AwaitExpression"
    )
      node = node.expression ?? node.argument;
    else return null;
  }
  return null;
}

type Registration = {
  kind: "test" | "suite";
  call: AstNode;
  chain: Chain;
  title: AstNode | undefined;
  callback: AstNode | undefined;
};

/** A call that registers a test or suite, not the factory that precedes it. */
function registration(call: AstNode): Registration | null {
  const chain = calleeChain(call.callee);
  if (!chain) return null;
  const kind = TEST_FUNCTIONS.has(chain.root)
    ? "test"
    : SUITE_FUNCTIONS.has(chain.root)
      ? "suite"
      : null;
  if (!kind) return null;
  const callee = call.callee as AstNode;
  if (
    callee.type === "MemberExpression" &&
    FACTORY_MODIFIERS.has(chain.members.at(-1) ?? "")
  )
    return null;
  const args = (call.arguments as AstNode[]) ?? [];
  if (args.length === 0) return null;
  return {
    kind,
    call,
    chain,
    title: args[0],
    callback: args.slice(1).find(isFunction),
  };
}

function staticString(node: AstNode | undefined): string | null {
  if (!node) return null;
  if (node.type === "Literal" && typeof node.value === "string")
    return node.value;
  if (
    node.type === "TemplateLiteral" &&
    (node.expressions as unknown[]).length === 0
  ) {
    const quasi = (node.quasis as AstNode[])[0];
    const value = quasi?.value as { cooked?: string } | undefined;
    return value?.cooked ?? null;
  }
  return null;
}

/** A value no code under test produced: a literal or a composite of literals. */
function isInert(node: unknown): boolean {
  if (!isNode(node)) return false;
  switch (node.type) {
    case "Literal":
      return !("regex" in node);
    case "TemplateLiteral":
      return (node.expressions as unknown[]).length === 0;
    case "Identifier":
      return ["undefined", "NaN", "Infinity"].includes(node.name as string);
    case "UnaryExpression":
      return (
        ["-", "+", "!"].includes(node.operator as string) &&
        isInert(node.argument)
      );
    case "ArrayExpression":
      return (node.elements as unknown[]).every(isInert);
    case "ObjectExpression":
      return (node.properties as AstNode[]).every(
        (property) =>
          property.type === "Property" &&
          !property.computed &&
          isInert(property.value),
      );
    case "TSAsExpression":
    case "TSSatisfiesExpression":
    case "ParenthesizedExpression":
      return isInert(node.expression);
    default:
      return false;
  }
}

function hasSideEffectSyntax(node: AstNode): boolean {
  let found = false;
  walk(node, (inner) => {
    if (
      inner.type === "CallExpression" ||
      inner.type === "NewExpression" ||
      inner.type === "AwaitExpression" ||
      inner.type === "UpdateExpression" ||
      inner.type === "AssignmentExpression" ||
      inner.type === "YieldExpression" ||
      inner.type === "TaggedTemplateExpression"
    )
      found = true;
  });
  return found;
}

/** `expect(actual)[.not].matcher(args)` when the callee is exactly that shape. */
function expectMatcher(
  call: AstNode,
): { actual: AstNode; modifiers: string[]; matcher: string } | null {
  const callee = call.callee;
  if (!isNode(callee) || callee.type !== "MemberExpression") return null;
  const names: string[] = [];
  let node: unknown = callee;
  while (
    isNode(node) &&
    node.type === "MemberExpression" &&
    !node.computed &&
    isNode(node.property) &&
    node.property.type === "Identifier"
  ) {
    names.push(node.property.name as string);
    node = node.object;
  }
  if (
    !isNode(node) ||
    node.type !== "CallExpression" ||
    !isNode(node.callee) ||
    node.callee.type !== "Identifier" ||
    node.callee.name !== "expect"
  )
    return null;
  const actual = (node.arguments as AstNode[])[0];
  if (!actual || names.length === 0) return null;
  return {
    actual,
    modifiers: names.slice(1).reverse(),
    matcher: names[0] as string,
  };
}

export interface JsAnalysis {
  findings: TestSmellFinding[];
  /** Set when the file could not be parsed; no rule ran. */
  parseError?: string;
}

export function analyzeJsTestSource(path: string, source: string): JsAnalysis {
  const oxc = loadOxcParser();
  if (!oxc) return { findings: [], parseError: "oxc-parser is unavailable" };
  let parsed: ParsedSource;
  try {
    parsed = oxc.parseSync(path, source);
  } catch (error) {
    return {
      findings: [],
      parseError: error instanceof Error ? error.message : String(error),
    };
  }
  const fatal = parsed.errors.find((error) => error.severity === "Error");
  if (fatal) return { findings: [], parseError: fatal.message };

  const lineStarts = [0];
  for (let i = 0; i < source.length; i++)
    if (source.charCodeAt(i) === 10) lineStarts.push(i + 1);
  const lineOf = (offset: number): number => {
    let low = 0;
    let high = lineStarts.length - 1;
    while (low < high) {
      const middle = (low + high + 1) >> 1;
      if ((lineStarts[middle] as number) <= offset) low = middle;
      else high = middle - 1;
    }
    return low + 1;
  };
  const lines = source.split("\n");
  const pragma = (text: string | undefined, code: string): boolean =>
    Boolean(
      IGNORE.exec(text ?? "")?.[1]
        ?.split(",")
        .map((entry) => entry.trim())
        .includes(code),
    );
  // The line above counts only when it is a comment of its own; a trailing
  // pragma there belongs to that line's statement.
  const ignored = (line: number, code: string): boolean =>
    pragma(lines[line - 1], code) ||
    (/^\s*(?:\/\/|\/\*|\*)/.test(lines[line - 2] ?? "") &&
      pragma(lines[line - 2], code));

  const findings: TestSmellFinding[] = [];
  const report = (
    node: AstNode,
    code: string,
    test: string,
    detail = "",
  ): void => {
    const line = lineOf(node.start);
    if (ignored(line, code)) return;
    findings.push({
      path,
      line,
      code,
      message: JS_TEST_SMELL_RULES[code] as string,
      test,
      detail,
    });
  };

  // Functions declared in this file: the async ones feed JS006, and the ones
  // that assert (directly or through each other) count as assertions in JS001.
  const declared = new Map<string, AstNode[]>();
  const declare = (name: string, fn: AstNode): void => {
    declared.set(name, [...(declared.get(name) ?? []), fn]);
  };
  walk(parsed.program, (node) => {
    if (node.type === "FunctionDeclaration" && isNode(node.id))
      declare(node.id.name as string, node);
    else if (
      node.type === "VariableDeclarator" &&
      isNode(node.id) &&
      node.id.type === "Identifier" &&
      isFunction(node.init)
    )
      declare(node.id.name as string, node.init);
  });
  // A name declared both async and sync in different scopes proves nothing.
  const asyncFunctions = new Set(
    [...declared]
      .filter(([, fns]) => fns.every((fn) => fn.async === true))
      .map(([name]) => name),
  );
  const helpers = new Set<string>();
  /**
   * True when running `fn` can fail an assertion. `contextParam` is the test
   * callback's plain first parameter: AVA, tap and node:test assert through it
   * (`t.is`, `t.assert.equal`).
   */
  const asserts = (fn: AstNode, contextParam?: string): boolean => {
    const visit = (node: AstNode, nested: boolean): boolean => {
      // A throw in a nested callback is fault injection, not a verdict.
      if (node.type === "ThrowStatement" && !nested) return true;
      if (
        node.type === "MemberExpression" &&
        isNode(node.property) &&
        node.property.type === "Identifier" &&
        node.property.name === "should"
      )
        return true;
      if (node.type === "ExpressionStatement") {
        const expression = node.expression as AstNode;
        // `expect(x);` asserts nothing until a matcher is reached on it.
        if (
          expression.type === "CallExpression" &&
          isNode(expression.callee) &&
          expression.callee.type === "Identifier" &&
          expression.callee.name === "expect"
        )
          return (expression.arguments as AstNode[]).some((argument) =>
            visit(argument, nested),
          );
      }
      if (node.type === "CallExpression") {
        const chain = calleeChain(node.callee);
        if (
          chain &&
          ([chain.root, ...chain.members].some((name) =>
            ASSERTION_NAME.test(name),
          ) ||
            helpers.has(chain.root) ||
            (chain.root === contextParam && chain.members.length > 0))
        )
          return true;
        // `values.forEach(check)` hands the assertion to the callee.
        if (
          (node.arguments as AstNode[]).some(
            (argument) =>
              argument.type === "Identifier" &&
              helpers.has(argument.name as string),
          )
        )
          return true;
      }
      const inner = nested || (node !== fn && isFunction(node));
      return children(node).some((child) => visit(child, inner));
    };
    return visit(fn, false);
  };
  for (let changed = true; changed; ) {
    changed = false;
    for (const [name, fns] of declared) {
      if (helpers.has(name) || !fns.some((fn) => asserts(fn))) continue;
      helpers.add(name);
      changed = true;
    }
  }

  const describeTest = (entry: Registration): string =>
    staticString(entry.title) ?? `${entry.chain.root}()`;

  const checkRegistration = (entry: Registration): void => {
    const { chain, call } = entry;
    const name = describeTest(entry);
    const anchor = entry.title ?? call;
    if (FOCUSED_ALIASES.has(chain.root) || chain.members.includes("only"))
      report(anchor, "JS002", name);
    const constantCondition = (modifier: string, value: boolean): boolean => {
      let found = false;
      walk(call.callee as AstNode, (node) => {
        if (node.type !== "CallExpression") return;
        const inner = calleeChain(node.callee);
        const argument = (node.arguments as AstNode[])[0];
        if (
          inner?.members.at(-1) === modifier &&
          argument?.type === "Literal" &&
          argument.value === value
        )
          found = true;
      });
      return found;
    };
    if (
      SKIPPED_ALIASES.has(chain.root) ||
      chain.members.includes("skip") ||
      constantCondition("skipIf", true) ||
      constantCondition("runIf", false)
    )
      report(anchor, "JS003", name);

    if (entry.kind !== "test" || !entry.callback) return;
    const param = (entry.callback.params as AstNode[])[0];
    if (
      asserts(
        entry.callback,
        param?.type === "Identifier" ? (param.name as string) : undefined,
      )
    )
      return;
    const title = staticString(entry.title) ?? "";
    const commented = parsed.comments.some(
      (comment) =>
        comment.start >= call.start &&
        comment.end <= call.end &&
        SMOKE.test(comment.value),
    );
    if (SMOKE.test(title) || commented) return;
    report(anchor, "JS001", name);
  };

  const checkSiblings = (statements: AstNode[]): void => {
    const titles = new Map<string, number>();
    const hooks = new Map<string, number>();
    for (const statement of statements) {
      if (statement.type !== "ExpressionStatement") continue;
      const call = statement.expression as AstNode;
      if (call.type !== "CallExpression") continue;
      const callee = call.callee as AstNode;
      if (callee.type === "Identifier" && HOOKS.has(callee.name as string)) {
        const hook = callee.name as string;
        const first = hooks.get(hook);
        if (first === undefined) hooks.set(hook, lineOf(call.start));
        else report(call, "JS005", hook, `first ${hook} on line ${first}`);
        continue;
      }
      const entry = registration(call);
      if (entry?.kind !== "test") continue;
      // A parameterized title names a different test for every row.
      if (callee.type === "CallExpression") continue;
      if (callee.type === "TaggedTemplateExpression") continue;
      const title = staticString(entry.title);
      if (title === null) continue;
      const first = titles.get(title);
      if (first === undefined) titles.set(title, lineOf(call.start));
      else
        report(
          entry.title as AstNode,
          "JS004",
          title,
          `first on line ${first}`,
        );
    }
  };

  const checkStatement = (statement: AstNode): void => {
    if (statement.type !== "ExpressionStatement") return;
    const expression = statement.expression as AstNode;
    if (expression.type !== "CallExpression") return;
    const callee = expression.callee as AstNode;
    if (
      callee.type === "Identifier" &&
      asyncFunctions.has(callee.name as string)
    ) {
      report(
        expression,
        "JS006",
        `${callee.name as string}()`,
        "async function called without await",
      );
      return;
    }
    const chain = calleeChain(callee);
    if (chain?.root !== "expect") return;
    const matcher = expectMatcher(expression);
    if (
      matcher?.modifiers.some(
        (name) => name === "resolves" || name === "rejects",
      )
    )
      report(
        expression,
        "JS006",
        `expect().${matcher.modifiers.join(".")}.${matcher.matcher}`,
        "async assertion is neither awaited nor returned",
      );
    else if (chain.members[0] === "poll" && chain.members.length > 1)
      report(
        expression,
        "JS006",
        "expect.poll()",
        "async assertion is neither awaited nor returned",
      );
  };

  const checkTautology = (call: AstNode): void => {
    const matcher = expectMatcher(call);
    const args = (call.arguments as AstNode[]) ?? [];
    if (matcher) {
      const label = `expect().${matcher.matcher}`;
      if (
        LITERAL_MATCHERS.has(matcher.matcher) &&
        isInert(matcher.actual) &&
        args.every(isInert)
      ) {
        report(call, "JS007", label, "every operand is a literal");
        return;
      }
      const expected = args[0];
      if (
        SELF_COMPARE_MATCHERS.has(matcher.matcher) &&
        args.length === 1 &&
        expected &&
        !hasSideEffectSyntax(matcher.actual) &&
        source.slice(matcher.actual.start, matcher.actual.end) ===
          source.slice(expected.start, expected.end)
      )
        report(call, "JS007", label, "compares a value with itself");
      return;
    }
    const chain = calleeChain(call.callee);
    if (chain?.root !== "assert") return;
    const method = chain.members.at(-1);
    const operands =
      method === undefined || method === "ok"
        ? args.slice(0, 1)
        : ASSERT_COMPARISONS.has(method)
          ? args.slice(0, 2)
          : [];
    if (
      operands.length > 0 &&
      operands.every(isInert) &&
      // `assert(false)` / `assert.ok(false)` is an explicit failure.
      !(operands.length === 1 && isFalsyLiteral(operands[0] as AstNode))
    )
      report(
        call,
        "JS007",
        method ? `assert.${method}` : "assert",
        "every operand is a literal",
      );
  };

  walk(parsed.program, (node) => {
    if (node.type === "Program" || node.type === "BlockStatement") {
      const statements = node.body as AstNode[];
      checkSiblings(statements);
      for (const statement of statements) checkStatement(statement);
      return;
    }
    if (node.type !== "CallExpression") return;
    const entry = registration(node);
    if (entry) checkRegistration(entry);
    checkTautology(node);
  });

  findings.sort((a, b) => a.line - b.line || a.code.localeCompare(b.code));
  return { findings };
}

function isFalsyLiteral(node: AstNode): boolean {
  return node.type === "Literal" && !node.value;
}
