import { describe, expect, it } from "vitest";
import { analyzeJsTestSource } from "./test-smells-js.js";

/**
 * `line:code:test` for each finding. A parse error is listed as an entry of its
 * own, so the exact-list assertions below fail on it.
 */
function findings(body: string, path = "sample.test.ts"): string[] {
  const result = analyzeJsTestSource(path, body);
  const parseError =
    result.parseError === undefined
      ? []
      : [`parse error: ${result.parseError}`];
  return [
    ...parseError,
    ...result.findings.map(
      (finding) => `${finding.line}:${finding.code}:${finding.test}`,
    ),
  ];
}

function codes(body: string): string[] {
  return analyzeJsTestSource("sample.test.ts", body).findings.map(
    (finding) => finding.code,
  );
}

describe("JS001 no assertion", () => {
  it("reports a test that calls code and checks nothing", () => {
    expect(findings('it("runs", () => {\n  run();\n});')).toEqual([
      "1:JS001:runs",
    ]);
  });

  it.each([
    ["a called matcher", "expect(run()).toBe(1);"],
    ["an awaited async matcher", "await expect(run()).resolves.toBe(1);"],
    ["expect.assertions", "expect.assertions(1); run();"],
    ["node assert", "assert.equal(run(), 1);"],
    ["a bare assert call", "assert(run());"],
    ["type-level assertions", "expectTypeOf(run()).toBeString();"],
    ["a named assertion helper", "expectDenied(run());"],
    ["a helper reached through an object", "harness.assertClean(run());"],
    ["a supertest expectation", 'await request(app).get("/").expect(200);'],
    ["a chai property assertion", "expect(run()).to.be.true;"],
    ["a should-style assertion", "run().should.equal(1);"],
    ["a guard throw", 'if (!run()) throw new Error("no result");'],
    [
      "a matcher inside a callback",
      "items.forEach((item) => expect(item).toBe(1));",
    ],
  ])("accepts %s", (_name, statement) => {
    expect(codes(`it("checks", async () => { ${statement} });`)).toEqual([]);
  });

  it("accepts assertions made through the test context parameter", () => {
    expect(codes('test("ava style", (t) => { t.is(run(), 1); });')).toEqual([]);
    expect(
      codes('test("node style", (t) => { t.assert.equal(run(), 1); });'),
    ).toEqual([]);
  });

  it("follows helpers declared in the file, including through each other", () => {
    const source = [
      "function check(value) { expect(value).toBe(1); }",
      "const checkAll = (values) => values.forEach(check);",
      'it("delegates", () => { checkAll(run()); });',
      'it("calls production code only", () => { collect(run()); });',
    ].join("\n");
    expect(findings(source)).toEqual(["4:JS001:calls production code only"]);
  });

  it("does not count a bare expect() or a throw inside a mock", () => {
    const source = [
      'it("bare", () => { expect(run()); });',
      'it("mock throws", () => { vi.fn(() => { throw new Error("x"); }); });',
    ].join("\n");
    expect(codes(source)).toEqual(["JS001", "JS001"]);
  });

  it.each([
    'it("smoke: boots the server", () => { boot(); });',
    'it("does not throw on an empty list", () => { render([]); });',
    'it("parses", () => {\n  // must not throw\n  parse(input);\n});',
  ])("accepts a test that states it only checks for a crash: %s", (source) => {
    expect(codes(source)).toEqual([]);
  });

  it("leaves tests without an inline body alone", () => {
    expect(codes('it.todo("later");\nit("shared", sharedBody);')).toEqual([]);
  });

  it("checks parameterized and option-carrying tests", () => {
    const source = [
      'it.each([1, 2])("row %s", (row) => { run(row); });',
      'it("slow", { timeout: 10 }, () => { run(); });',
      'test.for([1])("for %s", (row) => { expect(run(row)).toBe(1); });',
    ].join("\n");
    expect(findings(source)).toEqual(["1:JS001:row %s", "2:JS001:slow"]);
  });
});

describe("JS002 focused and JS003 skipped tests", () => {
  it.each([
    'it.only("a", () => { expect(run()).toBe(1); });',
    'test.only("a", () => { expect(run()).toBe(1); });',
    'describe.only("a", () => {});',
    'fit("a", () => { expect(run()).toBe(1); });',
    'fdescribe("a", () => {});',
    'it.only.each([1])("a %s", (n) => { expect(run(n)).toBe(1); });',
  ])("reports a focused test: %s", (source) => {
    expect(codes(source)).toEqual(["JS002"]);
  });

  it.each([
    'it.skip("a", () => { expect(run()).toBe(1); });',
    'describe.skip("a", () => {});',
    'xit("a", () => { expect(run()).toBe(1); });',
    'xdescribe("a", () => {});',
    'it.skip.each([1])("a %s", (n) => { expect(run(n)).toBe(1); });',
    'it.skipIf(true)("a", () => { expect(run()).toBe(1); });',
    'it.runIf(false)("a", () => { expect(run()).toBe(1); });',
  ])("reports an unconditionally skipped test: %s", (source) => {
    expect(codes(source)).toEqual(["JS003"]);
  });

  it("allows conditional skips, todo markers and runtime skips", () => {
    const source = [
      'it.skipIf(process.platform === "win32")("posix", () => { expect(run()).toBe(1); });',
      'describe.runIf(hasDocker)("docker", () => {});',
      'it.todo("later");',
      'it("maybe", (context) => { if (!ready) context.skip(); expect(run()).toBe(1); });',
      "const maybe = ready ? it : it.skip;",
    ].join("\n");
    expect(codes(source)).toEqual([]);
  });
});

describe("JS004 duplicate titles and JS005 duplicate hooks", () => {
  it("reports the second sibling test with the same title", () => {
    const source = [
      'describe("suite", () => {',
      '  it("same", () => { expect(a()).toBe(1); });',
      '  it("same", () => { expect(b()).toBe(1); });',
      "});",
    ].join("\n");
    expect(findings(source)).toEqual(["3:JS004:same"]);
  });

  it("allows the same title in different suites, branches and table rows", () => {
    const source = [
      'describe("a", () => { it("same", () => { expect(a()).toBe(1); }); });',
      'describe("b", () => { it("same", () => { expect(b()).toBe(1); }); });',
      'if (posix) { it("same", () => { expect(c()).toBe(1); }); }',
      'else { it("same", () => { expect(d()).toBe(1); }); }',
      'it.each([1])("row", (n) => { expect(e(n)).toBe(1); });',
      'it.each([2])("row", (n) => { expect(f(n)).toBe(1); });',
    ].join("\n");
    expect(codes(source)).toEqual([]);
  });

  it("reports a hook registered twice in one scope", () => {
    const source = [
      'describe("suite", () => {',
      "  beforeEach(() => reset());",
      "  afterEach(() => clean());",
      "  beforeEach(() => seed());",
      '  describe("inner", () => { beforeEach(() => more()); });',
      "});",
    ].join("\n");
    expect(findings(source)).toEqual(["4:JS005:beforeEach"]);
  });
});

describe("JS006 floating promise", () => {
  it("reports an async matcher used as a bare statement", () => {
    const source = [
      'it("a", async () => {',
      "  expect(load()).resolves.toBe(1);",
      "  expect(load()).rejects.toThrow();",
      "  expect.poll(() => read()).toBe(1);",
      "});",
    ].join("\n");
    expect(codes(source)).toEqual(["JS006", "JS006", "JS006"]);
  });

  it("allows an async matcher that is awaited, returned or collected", () => {
    const source = [
      'it("a", async () => {',
      "  await expect(load()).resolves.toBe(1);",
      "  const pending = expect(load()).rejects.toThrow();",
      "  checks.push(expect(load()).resolves.toBe(2));",
      "  await pending;",
      "  return expect(load()).resolves.toBe(3);",
      "});",
      'it("b", () => expect(load()).resolves.toBe(4));',
    ].join("\n");
    expect(codes(source)).toEqual([]);
  });

  it("reports an unawaited call to an async function declared in the file", () => {
    const source = [
      "async function seed() {}",
      "const drain = async () => {};",
      "function sync() {}",
      'it("a", async () => {',
      "  seed();",
      "  drain();",
      "  sync();",
      "  await seed();",
      "  void drain();",
      "  seed().catch(() => {});",
      "  expect(read()).toBe(1);",
      "});",
    ].join("\n");
    expect(findings(source)).toEqual(["5:JS006:seed()", "6:JS006:drain()"]);
  });

  it("ignores a name that is async in one scope and sync in another", () => {
    const source = [
      'it("a", async () => { const run = async () => {}; await run(); expect(x()).toBe(1); });',
      'it("b", () => { const run = () => {}; run(); expect(x()).toBe(1); });',
    ].join("\n");
    expect(codes(source)).toEqual([]);
  });
});

describe("JS007 tautological assertion", () => {
  it.each([
    "expect(true).toBe(true);",
    "expect(1).not.toBe(2);",
    'expect("a").toEqual("a");',
    "expect([1, 2]).toHaveLength(2);",
    "expect(undefined).toBeUndefined();",
    "expect(value).toBe(value);",
    "expect(result.items).toEqual(result.items);",
    "assert(true);",
    "assert.ok(1);",
    "assert.strictEqual(1, 1);",
  ])("reports %s", (statement) => {
    expect(codes(`it("a", () => { ${statement} });`)).toEqual(["JS007"]);
  });

  it.each([
    ["an expected value written first", 'expect("ready").toBe(status());'],
    ["a literal compared with a variable", "expect(3).toBe(count);"],
    ["a determinism check", "expect(build()).toEqual(build());"],
    ["a custom matcher under test", "expect(5).toBeWithinRange(1, 10);"],
    ["an explicit failure", "assert(false);"],
    ["a computed actual", 'expect(typeof value).toBe("string");'],
    ["a production value", "expect(run()).toBe(true);"],
  ])("allows %s", (_name, statement) => {
    expect(codes(`it("a", () => { ${statement} });`)).toEqual([]);
  });
});

describe("pragmas and parsing", () => {
  it("honors an ignore pragma on the reported line or the line above", () => {
    const source = [
      'it("a", () => {',
      "  // test-smell: ignore[JS007] matcher sanity",
      "  expect(true).toBe(true);",
      "  expect(1).toBe(1); // test-smell: ignore[JS001, JS007] same",
      "  expect(2).toBe(2);",
      "});",
    ].join("\n");
    expect(findings(source)).toEqual(["5:JS007:expect().toBe"]);
  });

  it("reads TypeScript, JSX and CommonJS test files", () => {
    expect(
      findings(
        'it("renders", () => { render(<App name={"a" as string} />); });',
        "app.test.tsx",
      ),
    ).toEqual(["1:JS001:renders"]);
    expect(
      findings(
        'const { test } = require("node:test");\ntest("a", () => { run(); });',
        "legacy.test.cjs",
      ),
    ).toEqual(["2:JS001:a"]);
  });

  it("returns a parse error instead of findings for unreadable source", () => {
    const result = analyzeJsTestSource("broken.test.ts", "const = ;");
    expect(result.findings).toEqual([]);
    expect(result.parseError).toBeTruthy();
  });
});
