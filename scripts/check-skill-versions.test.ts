import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { EXTERNAL_SKILLS } from "../apps/cli/constants/external-sources.js";
import {
  findMentions,
  findMoved,
  findOutdated,
  isBehind,
  newestVersions,
  readMentions,
  updateIssue,
} from "./check-skill-versions.js";

// The pause before a registry is asked again.
vi.mock("node:timers/promises", () => ({ setTimeout: async () => {} }));

const REPO = "https://api.github.com/repos/owner/repo";
const ISSUES = `${REPO}/issues?creator=github-actions[bot]&state=open&per_page=100`;

/** Answers `GET <url>` or `POST <url>`; everything else is not found. */
function serve(answers: Record<string, unknown>) {
  const fetch = vi.fn(async (url: string, init: RequestInit = {}) => {
    const answer = answers[`${init.method ?? "GET"} ${url}`];
    if (answer === undefined) return new Response("", { status: 404 });
    return new Response(
      typeof answer === "string" ? answer : JSON.stringify(answer),
    );
  });
  vi.stubGlobal("fetch", fetch);
  return fetch;
}

const found = (...lines: string[]) =>
  findMentions("a.md", lines.join("\n")).map(
    ({ text, source }) => `${text} | ${source}`,
  );

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

describe("findMentions", () => {
  it("finds products by the names that the texts use", () => {
    expect(
      found(
        "- **ORM**: SQLx 0.8. The examples do not fit SQLx 0.9: it splits",
        "| Framework | `next@16+` (App Router) + `react@19+` |",
        "## Navigation: React Navigation v7 (native-stack)",
        "- **Terraform >= 1.11**: write-only arguments",
        "    terraform_version: 1.17.3 # the default is `latest`",
        "Run `bunx @google/design.md@0.5.0 lint`",
      ),
    ).toEqual([
      "SQLx 0.8 | crates:sqlx",
      "SQLx 0.9 | crates:sqlx",
      "next@16+ | npm:next",
      "react@19+ | npm:react",
      "React Navigation v7 | npm:@react-navigation/native",
      "Terraform >= 1.11 | github:hashicorp/terraform",
      "terraform_version: 1.17.3 | github:hashicorp/terraform",
      "@google/design.md@0.5.0 | npm:@google/design.md",
    ]);
  });

  it("takes no other number for a version", () => {
    expect(
      found(
        "Leave splitting to Voicebox: 10,000 characters per call",
        "Voicebox 10,000 characters",
        "the next 3 steps of `paper@1`",
        "family=Inter:wght@400",
        "`androidx.room3:room3-runtime`",
      ),
    ).toEqual([]);
  });

  it("finds the lines of manifests without a list of names", () => {
    expect(
      found(
        '  "version": "28.1.4",',
        '  "devDependencies": {',
        '    "@types/some-library": "~4.31.0", // a comment',
        "  },",
        '  "schemaVersion": "1.0"',
        "dependencies:",
        "  some_package: ^17.3.0",
        "  port: 8080",
      ),
    ).toEqual([
      "@types/some-library ~4.31.0 | npm:@types/some-library",
      "some_package ^17.3.0 | pub:some_package",
    ]);
  });

  it("finds actions, also those that are pinned to a commit", () => {
    expect(
      found(
        "      - uses: owner/tool/sub/path@v7",
        "        uses: owner/other@dfe3c3f87815947d99a8997f908cb6525fc44e9e # v4.1",
        "      - uses: owner/third@main",
        "      - uses: ./.github/actions/setup",
      ),
    ).toEqual([
      "owner/tool@v7 | github:owner/tool",
      "owner/other@v4.1 | github:owner/other",
    ]);
  });
});

describe("readMentions", () => {
  it("reads the texts under .agents and names file and line", () => {
    const root = mkdtempSync(join(tmpdir(), "skill-versions-"));
    try {
      for (const folder of ["agents", "rules", "skills/oma-x", "workflows"])
        mkdirSync(join(root, ".agents", folder), { recursive: true });
      const skill = join(root, ".agents/skills/oma-x");
      writeFileSync(join(skill, "SKILL.md"), "# Title\n\nAngular 22\n");
      writeFileSync(join(skill, "tool.py"), "# Angular 21\n");
      writeFileSync(join(root, ".agents/rules/web.md"), "React 19\n");

      expect(readMentions(root).map(({ place }) => place)).toEqual([
        ".agents/rules/web.md:1",
        ".agents/skills/oma-x/SKILL.md:3",
      ]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
});

describe("isBehind", () => {
  it.each([
    ["16", "17.0.1", true],
    ["v4", "v7.1.0", true],
    ["7.3.10", "7.9.0", false],
    ["18", "17.4", false],
    ["0.8", "0.9.1", true],
    ["0.66.0", "0.66.2", false],
    ["0.9", "1.0.0", true],
    ["1.2", "0.9", false],
  ])("%s, newest %s: %s", (named, newest, behind) => {
    expect(isBehind(named, newest)).toBe(behind);
  });
});

describe("findOutdated", () => {
  const listed = (
    texts: Record<string, string>,
    newest: Record<string, string>,
    checked: Record<string, string> = {},
  ) =>
    findOutdated(
      Object.entries(texts).flatMap(([path, content]) =>
        findMentions(`.agents/${path}`, content),
      ),
      new Map(Object.entries(newest)),
      checked,
    ).map(({ place, text, newest }) => `${place} ${text} -> ${newest}`);

  it("goes by the highest version that a skill names", () => {
    const texts = {
      "skills/oma-web/SKILL.md": "Next.js 16",
      "skills/oma-web/old.md": "Next.js 15 and older: `priority`",
    };
    expect(listed(texts, { "npm:next": "16.4.0" })).toEqual([]);
    expect(listed(texts, { "npm:next": "17.0.1" })).toEqual([
      ".agents/skills/oma-web/SKILL.md:1 Next.js 16 -> 17.0.1",
    ]);
  });

  it("looks at each skill by itself", () => {
    expect(
      listed(
        {
          "rules/web.md": "TypeScript 6",
          "skills/oma-api/SKILL.md": "TypeScript 5.4+",
          "skills/oma-web/SKILL.md": "TypeScript 7",
        },
        { "npm:typescript": "7.1.2" },
      ),
    ).toEqual([
      ".agents/rules/web.md:1 TypeScript 6 -> 7.1.2",
      ".agents/skills/oma-api/SKILL.md:1 TypeScript 5.4+ -> 7.1.2",
    ]);
  });

  it("leaves out a release that somebody has looked at", () => {
    const texts = { "skills/oma-app/a.md": "Jest 29" };
    const checked = { "oma-app npm:jest": "30" };
    expect(listed(texts, { "npm:jest": "30.5.2" }, checked)).toEqual([]);
    expect(listed(texts, { "npm:jest": "31.0.0" }, checked)).toHaveLength(1);
  });

  it("lists a product once for each line", () => {
    expect(
      listed(
        { "skills/oma-api/a.md": "Prisma 7 (install `prisma@7`)" },
        { "npm:prisma": "8.0.1" },
      ),
    ).toEqual([".agents/skills/oma-api/a.md:1 Prisma 7 -> 8.0.1"]);
  });
});

describe("newestVersions", () => {
  const checkov = "github:bridgecrewio/checkov-action";
  const tags =
    "https://api.github.com/repos/bridgecrewio/checkov-action/git/matching-refs/tags/v";

  it("reads the highest stable Checkov tag anonymously", async () => {
    vi.stubEnv("GH_TOKEN", "a-token");
    const fetch = serve({
      [`GET ${tags}`]: [
        { ref: "refs/tags/v12.9.0" },
        { ref: "refs/tags/v13.10.0" },
        { ref: "refs/tags/v13.9.0" },
        { ref: "refs/tags/v14" },
        { ref: "refs/tags/v14.0.0-rc.1" },
      ],
    });

    const newest = await newestVersions([checkov]);

    expect(newest.get(checkov)).toBe("13.10.0");
    expect(fetch).toHaveBeenCalledTimes(1);
    const headers = new Headers(fetch.mock.calls[0]?.[1]?.headers);
    expect(headers.has("Authorization")).toBe(false);
  });

  it("rejects the comparison if Checkov has no full version", async () => {
    serve({
      "GET https://registry.npmjs.org/zod/latest": { version: "4.0.1" },
      [`GET ${tags}`]: [{ ref: "refs/tags/v12" }],
    });

    await expect(newestVersions(["npm:zod", checkov])).rejects.toThrow(
      `${checkov}: no version in the answer`,
    );
  });

  it("reports a forbidden Checkov tag lookup", async () => {
    vi.stubGlobal("fetch", async () => new Response(null, { status: 403 }));

    await expect(newestVersions([checkov])).rejects.toThrow(
      `${checkov}: ${tags}: HTTP 403`,
    );
  });

  it("asks the registry of each product", async () => {
    vi.stubEnv("GH_TOKEN", "a-token");
    const fetch = serve({
      "GET https://registry.npmjs.org/@nestjs/core/latest": {
        version: "12.7.6",
      },
      "GET https://pypi.org/pypi/litestar/json": {
        info: { version: "2.25.0" },
      },
      "GET https://pub.dev/api/packages/go_router": {
        latest: { version: "18.2.1" },
      },
      "GET https://api.github.com/repos/swiftlang/swift/releases/latest": {
        tag_name: "swift-6.4.4-RELEASE",
      },
      "GET https://index.crates.io/sq/lx/sqlx": [
        '{"vers":"0.10.0","yanked":true}',
        '{"vers":"0.9.1","yanked":false}',
        '{"vers":"0.10.0-alpha.1","yanked":false}',
        '{"vers":"0.8.7","yanked":false}',
        "",
      ].join("\n"),
      "GET https://dl.google.com/android/maven2/com/android/tools/build/gradle/maven-metadata.xml":
        "<release>9.7.0-alpha01</release><version>9.5.0</version><version>9.10.0</version><version>9.7.0-alpha01</version>",
    });

    const newest = await newestVersions([
      "npm:@nestjs/core",
      "npm:@nestjs/core",
      "pypi:litestar",
      "pub:go_router",
      "github:swiftlang/swift",
      "crates:sqlx",
      "google:com.android.tools.build:gradle",
    ]);

    expect(Object.fromEntries(newest)).toEqual({
      "npm:@nestjs/core": "12.7.6",
      "pypi:litestar": "2.25.0",
      "pub:go_router": "18.2.1",
      "github:swiftlang/swift": "6.4.4",
      "crates:sqlx": "0.9.1",
      "google:com.android.tools.build:gradle": "9.10.0",
    });
    expect(fetch).toHaveBeenCalledTimes(6);
    const withToken = fetch.mock.calls
      .filter(([, init]) => new Headers(init?.headers).has("Authorization"))
      .map(([url]) => new URL(url).host);
    expect(withToken).toEqual(["api.github.com"]);
  });

  it("asks again when a registry is busy", async () => {
    const fetch = vi
      .fn()
      .mockResolvedValueOnce(new Response("", { status: 503 }))
      .mockResolvedValueOnce(new Response('{"version":"4.0.1"}'));
    vi.stubGlobal("fetch", fetch);

    const newest = await newestVersions(["npm:zod"]);

    expect(newest.get("npm:zod")).toBe("4.0.1");
  });

  it("gives no incomplete list, and names what it did not find", async () => {
    serve({
      "GET https://registry.npmjs.org/zod/latest": { version: "4.0.1" },
    });

    await expect(newestVersions(["npm:zod", "npm:gone"])).rejects.toThrow(
      "npm:gone: https://registry.npmjs.org/gone/latest: HTTP 404",
    );
  });
});

describe("findMoved", () => {
  const head = (repository: string) =>
    `GET https://api.github.com/repos/${repository}/commits/HEAD`;

  it("lists a repository with a newer commit than the pinned one", async () => {
    serve({
      [head("a/moved")]: { sha: "new" },
      [head("a/still")]: { sha: "pinned" },
      [head("a/read")]: { sha: "seen" },
      [head("a/again")]: { sha: "newer" },
    });

    expect(
      await findMoved(
        {
          "a/moved": "old",
          "a/still": "pinned",
          "a/read": "old",
          "a/again": "old",
        },
        { "a/read": "seen", "a/again": "seen" },
      ),
    ).toMatchObject([
      {
        place: "apps/cli/constants/external-sources.ts",
        text: "a/moved@old",
        newest: "new",
      },
      { text: "a/again@old", newest: "newer" },
    ]);
  });

  it("asks for the repositories that OMA loads skills from", async () => {
    const fetch = serve(
      Object.fromEntries(
        Object.entries(EXTERNAL_SKILLS).map(([repository, sha]) => [
          head(repository),
          { sha },
        ]),
      ),
    );

    expect(await findMoved()).toEqual([]);
    expect(fetch).toHaveBeenCalledTimes(Object.keys(EXTERNAL_SKILLS).length);
  });

  it("gives no incomplete list when a repository does not answer", async () => {
    serve({ [head("a/still")]: { sha: "pinned" } });

    await expect(
      findMoved({ "a/still": "pinned", "a/gone": "old" }),
    ).rejects.toThrow("a/gone/commits/HEAD: HTTP 404");
  });
});

describe("updateIssue", () => {
  const outdated = findOutdated(
    findMentions(".agents/skills/oma-api/a.md", "NestJS 12, `prisma@7`"),
    new Map([
      ["npm:@nestjs/core", "12.7.6"],
      ["npm:prisma", "8.0.1"],
    ]),
  );
  // Release Please opens its pull requests under the same name.
  const release = {
    number: 3,
    body: "I have created a release",
    pull_request: {},
  };

  it("opens one issue and keeps it up to date", async () => {
    let fetch = serve({
      [`GET ${ISSUES}`]: [release],
      [`POST ${REPO}/issues`]: { number: 12 },
    });
    expect(await updateIssue("owner/repo", outdated)).toBe("Opened issue 12.");
    const { title, body } = JSON.parse(String(fetch.mock.calls[1]?.[1]?.body));
    expect(title).toBe("Outdated versions in the texts for agents");
    expect(body).toContain(
      "| `.agents/skills/oma-api/a.md:1` | `prisma@7` | `8.0.1` |",
    );
    // An "@" outside of a code span would call somebody.
    expect(body.replaceAll(/`[^`]*`/g, "")).not.toContain("@");

    fetch = serve({
      [`GET ${ISSUES}`]: [release, { number: 12, body }],
      [`PATCH ${REPO}/issues/12`]: { number: 12 },
    });
    expect(await updateIssue("owner/repo", outdated)).toBe("Updated issue 12.");
    expect(JSON.parse(String(fetch.mock.calls[1]?.[1]?.body))).toEqual({
      body,
    });

    fetch = serve({
      [`GET ${ISSUES}`]: [release, { number: 12, body }],
      [`PATCH ${REPO}/issues/12`]: { number: 12 },
    });
    expect(await updateIssue("owner/repo", [])).toBe("Closed issue 12.");
    expect(JSON.parse(String(fetch.mock.calls[1]?.[1]?.body))).toEqual({
      state: "closed",
      state_reason: "completed",
    });
  });

  it("changes nothing when nothing is behind and no issue is open", async () => {
    const fetch = serve({ [`GET ${ISSUES}`]: [release] });

    expect(await updateIssue("owner/repo", [])).toBe("There is no open issue.");
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it("sends the new issue only once, also when GitHub reports an error", async () => {
    const fetch = serve({ [`GET ${ISSUES}`]: [] });

    await expect(updateIssue("owner/repo", outdated)).rejects.toThrow(
      `${REPO}/issues: HTTP 404`,
    );
    expect(fetch).toHaveBeenCalledTimes(2);
  });
});
