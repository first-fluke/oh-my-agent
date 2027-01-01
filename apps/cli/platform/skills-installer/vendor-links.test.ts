import {
  existsSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { linkedPath } from "../../../../.agents/hooks/core/fs-utils.js";
import { createPersistentFixture } from "../../test/persistent-fixture.js";
import { createLink } from "../fs-link.js";
import { _resetInstallContext, setInstallContext } from "../install-context.js";
import { replaceLinkText, VendorLinks } from "./vendor-links.js";

const testHome = vi.hoisted(() => ({ path: undefined as string | undefined }));
vi.mock("node:os", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:os")>();
  return { ...actual, homedir: () => testHome.path ?? actual.homedir() };
});

describe("VendorLinks", () => {
  let root: string;
  let oma: string;

  beforeEach(() => {
    root = createPersistentFixture("oma-vendor-links-");
    oma = join(root, "custom-oma");
    mkdirSync(join(oma, ".agents", "skills", "oma-test"), { recursive: true });
    writeFileSync(
      join(oma, ".agents", "skills", "oma-test", "SKILL.md"),
      "# oma-test\n",
    );
    mkdirSync(join(oma, ".agents", "workflows"), { recursive: true });
    writeFileSync(
      join(oma, ".agents", "workflows", "daily.md"),
      "---\nname: daily\n---\nsteps\n",
    );
  });

  afterEach(() => {
    testHome.path = undefined;
    _resetInstallContext();
    rmSync(root, { recursive: true, force: true });
  });

  it("matches canonical ~/.agents roots in global mode when ~/.agents is a symlink", () => {
    const home = join(root, "home");
    const realAgents = join(root, "my", "dotfiles", "agents");
    mkdirSync(join(realAgents, "skills", "oma-test"), { recursive: true });
    writeFileSync(
      join(realAgents, "skills", "oma-test", "SKILL.md"),
      "# oma-test\n",
    );
    mkdirSync(home, { recursive: true });
    createLink(realAgents, join(home, ".agents"), "dir");

    testHome.path = home;
    setInstallContext({ mode: "global", installRoot: oma });

    const vendorLink = join(home, ".codex", "skills", "oma-test");
    mkdirSync(dirname(vendorLink), { recursive: true });
    createLink(join(realAgents, "skills", "oma-test"), vendorLink, "dir");

    const links = new VendorLinks(oma);
    expect(links.entry(vendorLink)).toEqual({
      source: resolve(oma, ".agents", "skills", "oma-test"),
      kind: "link",
      live: true,
    });
  });

  it("reports live: false for a broken relative symlink even when lexical target exists", {
    skip: process.platform === "win32",
  }, () => {
    const home = join(root, "home");
    const realShared = join(root, "my", "dotfiles", "agents", "skills");
    mkdirSync(realShared, { recursive: true });
    mkdirSync(home, { recursive: true });
    createLink(join(realShared, ".."), join(home, ".agents"), "dir");

    testHome.path = home;
    setInstallContext({ mode: "global", installRoot: oma });

    const shared = join(home, ".agents", "skills");
    const source = resolve(oma, ".agents", "skills", "oma-test");
    const broken = join(shared, "oma-test");
    // Lexical `relative(shared, source)` resolves back to `source` via `home/.agents/skills`,
    // but the OS follows `..` from `realShared` (deeper), so `broken` does not open.
    symlinkSync(relative(shared, source), broken, "dir");
    expect(existsSync(source)).toBe(true);
    expect(existsSync(broken)).toBe(false);

    const links = new VendorLinks(oma);
    expect(links.entry(broken)).toEqual({
      source,
      kind: "link",
      live: false,
    });
  });

  it("rejects replaceLinkText when target escapes ssotBase without deleting the file", {
    skip: process.platform === "win32",
  }, () => {
    const outside = join(root, "outside.md");
    writeFileSync(outside, "secret\n");
    const evilWorkflow = join(oma, ".agents", "workflows", "evil.md");
    symlinkSync(outside, evilWorkflow, "file");

    const linkTextFile = join(oma, ".agents", "skills", "evil", "SKILL.md");
    mkdirSync(dirname(linkTextFile), { recursive: true });
    const raw = "../../workflows/evil.md";
    writeFileSync(linkTextFile, raw);

    const links = new VendorLinks(oma);
    expect(links.place(linkTextFile, evilWorkflow, "file")).toBe(
      "source escapes SSOT base",
    );
    expect(lstatSync(linkTextFile).isFile()).toBe(true);
    expect(readFileSync(linkTextFile, "utf-8")).toBe(raw);

    expect(
      replaceLinkText(linkTextFile, raw, "file", join(oma, ".agents")),
    ).toBe("source escapes SSOT base");
    expect(readFileSync(linkTextFile, "utf-8")).toBe(raw);
  });
});

describe("linkedPath size guard", () => {
  let root: string;

  beforeEach(() => {
    root = createPersistentFixture("oma-linked-path-");
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
  });

  it("reads small Git link-text files up to 4096 bytes and skips larger files", () => {
    const small = join(root, "small");
    writeFileSync(small, "../../workflows/daily.md");
    expect(linkedPath(small)).toBe(
      resolve(dirname(small), "../../workflows/daily.md"),
    );

    const large = join(root, "large");
    writeFileSync(large, `../${"a".repeat(4096)}`);
    expect(linkedPath(large)).toBeUndefined();
  });
});
