/**
 * Compares the versions that the texts under .agents/ name with the newest
 * releases, and prints the places that are behind. With --issue it also keeps
 * them in one GitHub issue (.github/workflows/skill-versions.yml).
 *
 * What counts is the highest version of a product that a skill names: "Next.js
 * 15 and older" beside Next.js 16 is no outdated text.
 *
 * It also lists a repository of apps/cli/constants/external-sources.ts, whose skills
 * OMA loads at one commit, when that is no longer its newest one.
 */
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { EXTERNAL_SKILLS } from "../apps/cli/constants/external-sources.js";

/**
 * Products that the texts call by name, and where their releases are listed.
 * Lines of a workflow, a package.json and a pubspec.yaml need no entry.
 * Runtimes and databases have none on purpose: there a text names the oldest
 * version that will do.
 */
const PRODUCTS: Record<string, string> = {
  "@google/design.md": "npm:@google/design.md",
  "Actix-web": "crates:actix-web",
  "Advanced Alchemy": "pypi:advanced-alchemy",
  AGP: "google:com.android.tools.build:gradle",
  "Android Gradle Plugin": "google:com.android.tools.build:gradle",
  Angular: "npm:@angular/core",
  Axum: "crates:axum",
  "Expo SDK": "npm:expo",
  getdesign: "npm:getdesign",
  GoRouter: "pub:go_router",
  Hilt: "github:google/dagger",
  Jest: "npm:jest",
  Kotlin: "github:JetBrains/kotlin",
  Ktor: "github:ktorio/ktor",
  Litestar: "pypi:litestar",
  MMKV: "npm:react-native-mmkv",
  NestJS: "npm:@nestjs/core",
  "Next.js": "npm:next",
  OPA: "github:open-policy-agent/opa",
  Prisma: "npm:prisma",
  React: "npm:react",
  "React Native": "npm:react-native",
  "React Navigation": "npm:@react-navigation/native",
  Riverpod: "pub:flutter_riverpod",
  RN: "npm:react-native",
  RNTL: "npm:@testing-library/react-native",
  Room: "google:androidx.room3:room3-runtime",
  "skills CLI": "npm:skills",
  SQLAlchemy: "pypi:sqlalchemy",
  SQLx: "crates:sqlx",
  Swift: "github:swiftlang/swift",
  Tailwind: "npm:tailwindcss",
  "Tailwind CSS": "npm:tailwindcss",
  TailwindCSS: "npm:tailwindcss",
  "TanStack Query": "npm:@tanstack/react-query",
  Terraform: "github:hashicorp/terraform",
  "terraform_version:": "github:hashicorp/terraform",
  TF: "github:hashicorp/terraform",
  "tflint_version:": "github:terraform-linters/tflint",
  TypeScript: "npm:typescript",
  Varlock: "npm:varlock",
  Vite: "npm:vite",
  Voicebox: "github:jamiepine/voicebox",
  Zod: "npm:zod",
  zod: "npm:zod",
  Zustand: "npm:zustand",
};

/**
 * Releases that somebody has looked at, while the texts of the skill stay as
 * they are. A place is listed again when a newer release than this comes out.
 * A repository that keeps its pin is entered by its name, with the newest
 * commit that was read.
 */
const CHECKED: Record<string, string> = {
  // The Nest CLI depends on TypeScript 6.
  "oma-backend npm:typescript": "7",
  // Expo SDK 58 comes with React Native 0.88 and TypeScript 6.
  "oma-mobile npm:react-native": "0.89",
  "oma-mobile npm:@react-native/jest-preset": "0.89",
  "oma-mobile npm:typescript": "7",
  // The Jest preset of React Native needs Jest 29.
  "oma-mobile npm:jest": "30",
  "oma-mobile npm:@types/jest": "30",
  "oma-mobile npm:babel-jest": "30",
  // MMKV 4.3.2 is built with 0.35.9.
  "oma-mobile npm:react-native-nitro-modules": "0.37",
};

const FOLDERS = ["agents", "rules", "skills"];
const ISSUE_TITLE = "Outdated versions in the texts for agents";
const ISSUE_MARK = "<!-- check-skill-versions -->";

export interface Mention {
  /** File and line, from the root of the repository. */
  place: string;
  /** What stands there, such as "SQLx 0.8+". */
  text: string;
  version: string;
  /** Registry and name, such as "crates:sqlx". */
  source: string;
}

export interface Outdated extends Mention {
  newest: string;
}

// Longer names first: "React Native 0.88" is no version of React.
const oneOf = (names: string[]) =>
  names
    .sort((a, b) => b.length - a.length)
    .map((name) => RegExp.escape(name))
    .join("|");
const npmPackages = Object.values(PRODUCTS)
  .filter((source) => source.startsWith("npm:"))
  .map((source) => source.slice("npm:".length));

/** "SQLx 0.8+", "React Navigation v7", "Terraform >= 1.11", "next@16+" */
const PRODUCT = new RegExp(
  `(?<![\\w@/.-])(?:(${oneOf(Object.keys(PRODUCTS))})[\\s>=≥]+v?|(${oneOf(npmPackages)})@)(\\d+(?:\\.\\d+)*)\\+?(?![\\w%]|,\\d)`,
  "g",
);
/** "uses: owner/name@v7", or a commit with the version in a comment */
const ACTION =
  /\buses:\s*["']?([\w.-]+\/[\w.-]+)[\w./-]*@([\w.-]+)["']?(?:\s+#\s*(\S+))?/;
/** A line inside the dependencies of a package.json */
const NPM = /^\s*"([@\w./-]+)":\s*"([~^]?(\d[\w.-]*))"/;
/** A line of a pubspec.yaml */
const PUB = /^\s+(\w+):\s*(\^(\d\S*))/;

export function findMentions(path: string, content: string): Mention[] {
  const mentions: Mention[] = [];
  let inDependencies = false;
  content.split("\n").forEach((line, index) => {
    const place = `${path}:${index + 1}`;
    const add = (text: string, version: string, source: string) =>
      mentions.push({ place, text, version, source });

    const [, action, ref, comment] = ACTION.exec(line) ?? [];
    const release = [ref, comment].find((text) =>
      /^v?\d+(\.\d+)*$/.test(text ?? ""),
    );
    if (release) add(`${action}@${release}`, release, `github:${action}`);

    if (/ependencies":\s*\{/.test(line)) inDependencies = true;
    else if (line.includes("}")) inDependencies = false;
    const npm = inDependencies && NPM.exec(line);
    if (npm) add(`${npm[1]} ${npm[2]}`, npm[3] ?? "", `npm:${npm[1]}`);

    const pub = PUB.exec(line);
    if (pub) add(`${pub[1]} ${pub[2]}`, pub[3] ?? "", `pub:${pub[1]}`);

    for (const [text, name, npmName, version] of line.matchAll(PRODUCT))
      add(
        text,
        version ?? "",
        name ? (PRODUCTS[name] ?? "") : `npm:${npmName}`,
      );
  });
  return mentions;
}

export function readMentions(root: string): Mention[] {
  return FOLDERS.flatMap((folder) =>
    readdirSync(join(root, ".agents", folder), {
      recursive: true,
      withFileTypes: true,
    }),
  )
    .filter((entry) => entry.isFile() && /\.(md|json|ya?ml)$/.test(entry.name))
    .map((entry) => join(entry.parentPath, entry.name))
    .sort()
    .flatMap((file) =>
      findMentions(
        relative(root, file).replaceAll("\\", "/"),
        readFileSync(file, "utf8"),
      ),
    );
}

/** Behind by a major version, or by a minor version below 1.0. */
export function isBehind(named: string, newest: string): boolean {
  const parts = (version: string) =>
    /(\d+)(?:\.(\d+))?/.exec(version)?.slice(1).map(Number) ?? [];
  const [major = 0, minor = 0] = parts(named);
  const [newestMajor = 0, newestMinor = 0] = parts(newest);
  return (
    major < newestMajor ||
    (major === 0 && newestMajor === 0 && minor < newestMinor)
  );
}

export function findOutdated(
  mentions: Mention[],
  newest: Map<string, string>,
  checked = CHECKED,
): Outdated[] {
  // ".agents/skills/oma-db/SKILL.md:7" belongs to oma-db, a rule to "rules".
  const key = ({ place, source }: Mention) => {
    const [, folder, skill] = place.split("/");
    return `${folder === "skills" ? skill : folder} ${source}`;
  };
  const highest = new Map<string, string>();
  for (const mention of mentions) {
    const known = highest.get(key(mention));
    if (!known || isBehind(known, mention.version))
      highest.set(key(mention), mention.version);
  }

  const outdated = new Map<string, Outdated>();
  for (const mention of mentions) {
    const { place, source, version } = mention;
    const known = highest.get(key(mention)) ?? "";
    const latest = newest.get(source) ?? "";
    if (
      isBehind(known, latest) &&
      isBehind(checked[key(mention)] ?? "", latest) &&
      !isBehind(version, known) &&
      !outdated.has(place + source)
    )
      outdated.set(place + source, { ...mention, newest: latest });
  }
  return [...outdated.values()];
}

async function ask(url: string, init: RequestInit = {}): Promise<string> {
  // Only a question is asked again: a second POST would open a second issue.
  const attempts = init.method ? 1 : 3;
  for (let attempt = 1; ; attempt++) {
    try {
      const response = await fetch(url, {
        ...init,
        headers: { "User-Agent": "check-skill-versions", ...init.headers },
        signal: AbortSignal.timeout(30_000),
      });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return await response.text();
    } catch (error) {
      if (attempt === attempts)
        throw new Error(`${url}: ${(error as Error).message}`);
      await wait(attempt * 1000);
    }
  }
}

async function github(path: string, method?: string, body?: object) {
  const token = process.env.GH_TOKEN;
  const answer = await ask(`https://api.github.com/repos/${path}`, {
    method,
    headers: {
      Accept: "application/vnd.github+json",
      ...(token && { Authorization: `Bearer ${token}` }),
    },
    body: body && JSON.stringify(body),
  });
  return JSON.parse(answer);
}

/** The highest one of a list that also names alphas and release candidates. */
const highestRelease = (versions: string[]) =>
  versions
    .filter((version) => /^\d+(\.\d+)*$/.test(version))
    .sort((a, b) => a.localeCompare(b, "en", { numeric: true }))
    .at(-1);

const REGISTRIES: Record<
  string,
  (name: string) => Promise<string | undefined>
> = {
  npm: async (name) =>
    JSON.parse(await ask(`https://registry.npmjs.org/${name}/latest`)).version,
  pypi: async (name) =>
    JSON.parse(await ask(`https://pypi.org/pypi/${name}/json`)).info.version,
  pub: async (name) =>
    JSON.parse(await ask(`https://pub.dev/api/packages/${name}`)).latest
      .version,
  github: async (name) => {
    if (name !== "bridgecrewio/checkov-action")
      return (await github(`${name}/releases/latest`)).tag_name;

    // Checkov publishes full vX.Y.Z tags and moves vX. Its GitHub Releases
    // stopped in 2022. Read all matching public refs without the job token.
    const url = `https://api.github.com/repos/${name}/git/matching-refs/tags/v`;
    const refs: { ref: string }[] = JSON.parse(await ask(url));
    return highestRelease(
      refs.map(
        ({ ref }) => ref.match(/^refs\/tags\/v(\d+\.\d+\.\d+)$/)?.[1] ?? "",
      ),
    );
  },
  // The index has a file per crate, with a JSON object per line for each
  // version. Names of less than four letters are in other folders.
  crates: async (name) => {
    const path = `${name.slice(0, 2)}/${name.slice(2, 4)}/${name}`;
    const lines = (await ask(`https://index.crates.io/${path}`)).trim();
    return highestRelease(
      lines
        .split("\n")
        .map((line) => JSON.parse(line))
        .filter(({ yanked }) => !yanked)
        .map(({ vers }) => vers),
    );
  },
  google: async (name) => {
    const path = name.replaceAll(/[.:]/g, "/");
    const list = await ask(
      `https://dl.google.com/android/maven2/${path}/maven-metadata.xml`,
    );
    return highestRelease(
      Array.from(
        list.matchAll(/<version>([^<]+)/g),
        ([, version]) => version ?? "",
      ),
    );
  },
};

export async function newestVersions(
  sources: string[],
): Promise<Map<string, string>> {
  const newest = new Map<string, string>();
  const problems: string[] = [];
  await Promise.all(
    [...new Set(sources)].map(async (source) => {
      const [registry = "", ...name] = source.split(":");
      try {
        const answer = await REGISTRIES[registry]?.(name.join(":"));
        // "swift-6.4.4-RELEASE" is 6.4.4.
        const version = /\d+(\.\d+)*/.exec(answer ?? "")?.[0];
        if (!version) throw new Error("no version in the answer");
        newest.set(source, version);
      } catch (error) {
        problems.push(`${source}: ${(error as Error).message}`);
      }
    }),
  );
  // An incomplete list would take places out of the issue that are behind.
  if (problems.length > 0) throw new Error(problems.sort().join("\n"));
  return newest;
}

/**
 * The pinned repositories whose default branch is at another commit than the
 * pinned one, and than one that somebody has read.
 */
export async function findMoved(
  pinned: Record<string, string> = EXTERNAL_SKILLS,
  checked = CHECKED,
): Promise<Outdated[]> {
  const moved = await Promise.all(
    Object.entries(pinned).map(async ([repository, commit]) => {
      const sha = String((await github(`${repository}/commits/HEAD`)).sha);
      if (sha === commit || sha === checked[repository]) return [];
      return {
        place: "apps/cli/constants/external-sources.ts",
        text: `${repository}@${commit}`,
        version: commit,
        source: `github:${repository}`,
        newest: sha,
      };
    }),
  );
  return moved.flat();
}

function issueBody(outdated: Outdated[]): string {
  // Code spans, because "@nestjs/core" in plain text calls a team by its name.
  const rows = outdated.map(
    ({ place, text, newest }) =>
      `| \`${place}\` | \`${text}\` | \`${newest}\` |`,
  );
  return `${ISSUE_MARK}
These texts name a version that is behind the newest release by a major version, or by a minor version below 1.0. A repository in \`apps/cli/constants/external-sources.ts\` is listed when it has a newer commit than the pinned one.

| Place | Names | Newest |
| --- | --- | --- |
${rows.join("\n")}

Try what the text says with the new version, then change the text. Before a new commit is pinned, read what changed, as \`apps/cli/constants/external-sources.ts\` says. If a text or a pin stays as it is, add the new version or commit to \`CHECKED\` in \`scripts/check-skill-versions.ts\` and say why.

\`.github/workflows/skill-versions.yml\` compares every week. It updates this issue, and closes it when nothing is behind.
`;
}

/** Keeps one open issue: opens, updates or closes it. */
export async function updateIssue(
  repository: string,
  outdated: Outdated[],
): Promise<string> {
  const issues: Array<{ number: number; body: string | null }> = await github(
    `${repository}/issues?creator=github-actions[bot]&state=open&per_page=100`,
  );
  const issue = issues.find(({ body }) => body?.startsWith(ISSUE_MARK));
  if (outdated.length === 0) {
    if (!issue) return "There is no open issue.";
    await github(`${repository}/issues/${issue.number}`, "PATCH", {
      state: "closed",
      state_reason: "completed",
    });
    return `Closed issue ${issue.number}.`;
  }
  const body = issueBody(outdated);
  if (issue) {
    await github(`${repository}/issues/${issue.number}`, "PATCH", { body });
    return `Updated issue ${issue.number}.`;
  }
  const { number } = await github(`${repository}/issues`, "POST", {
    title: ISSUE_TITLE,
    body,
  });
  return `Opened issue ${number}.`;
}

if (import.meta.main) {
  const mentions = readMentions(fileURLToPath(new URL("..", import.meta.url)));
  const newest = await newestVersions(mentions.map(({ source }) => source));
  const outdated = [...findOutdated(mentions, newest), ...(await findMoved())];
  for (const { place, text, newest } of outdated)
    console.log(`${place.padEnd(76)} ${text.padEnd(40)} ${newest}`);
  if (outdated.length === 0) console.log("Nothing is behind.");
  if (process.argv.includes("--issue"))
    console.log(
      await updateIssue(process.env.GITHUB_REPOSITORY ?? "", outdated),
    );
}
