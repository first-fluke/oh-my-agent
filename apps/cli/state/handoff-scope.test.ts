import { describe, expect, it } from "vitest";
import { deriveHandoffScope, normalizeRemote } from "./handoff-scope.js";

const base = {
  profile: "0",
  namespace: "profile-A",
  projectId: "tree-A",
  sid: "s1",
  commonDir: "/work/.git",
  origin: "git@example.org:team/Project.git",
  branch: "Fix/abc",
};
describe("handoff scope", () => {
  it.each([
    "ssh://git@EXAMPLE.org:22/team/Project.git",
    "https://name:password@example.org/team/Project.git/",
    "git@example.org:team/Project.git",
  ])("drops credentials and transport from %s", (url) => {
    expect(normalizeRemote(url)).toBe("example.org/team/Project");
  });
  it("rejects ambiguous repositories and preserves fork owners", () => {
    for (const value of [
      "file:///tmp/team/repo",
      "https://host/../repo",
      "a\nb",
      "https://host/team/repo?x=1",
    ])
      expect(normalizeRemote(value)).toBeNull();
    const first = deriveHandoffScope(base);
    expect(
      deriveHandoffScope({
        ...base,
        origin: "https://example.org/fork/Project.git",
      }).repo,
    ).not.toBe(first.repo);
    expect(JSON.stringify(first)).not.toMatch(/team|example|Project|Fix/);
  });
  it("shares a work key, never a writer, across worktrees", () => {
    const first = deriveHandoffScope(base);
    const next = deriveHandoffScope({
      ...base,
      projectId: "tree-B",
      origin: "https://example.org/team/Project",
    });
    expect(next).toEqual({
      ...first,
      writer: expect.not.stringMatching(first.writer),
    });
    expect(deriveHandoffScope({ ...base, branch: "fix/abc" }).work).not.toBe(
      first.work,
    );
    for (const change of [{ profile: "1" }, { namespace: "other" }])
      expect(deriveHandoffScope({ ...base, ...change }).repo).not.toBe(
        first.repo,
      );
  });
  it("falls back to the common directory, and outside Git to the project path", () => {
    const local = { ...base, origin: null };
    const other = { ...local, projectId: "tree-B" };
    expect(deriveHandoffScope(local).repo).toBe(deriveHandoffScope(other).repo);
    expect(deriveHandoffScope({ ...local, commonDir: null }).repo).not.toBe(
      deriveHandoffScope({ ...other, commonDir: null }).repo,
    );
  });
  it("isolates detached or ambiguous streams even with explicit work", () => {
    for (const change of [
      { branch: null },
      { explicit: "issue:1,issue:2" },
      { origin: "a\nb" },
    ]) {
      const input = { ...base, explicit: "issue:1", ...change };
      expect(deriveHandoffScope(input).repo).not.toBe(
        deriveHandoffScope({ ...input, sid: "s2" }).repo,
      );
    }
    const issue = deriveHandoffScope({ ...base, explicit: "issue:1" });
    expect(
      deriveHandoffScope({ ...base, branch: "different", explicit: "issue:1" })
        .work,
    ).toBe(issue.work);
    expect(deriveHandoffScope({ ...base, explicit: "pr:1" }).work).not.toBe(
      issue.work,
    );
  });
});
