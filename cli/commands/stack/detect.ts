import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { listedFiles } from "../../io/project-files.js";
import {
  IGNORED_DIRS,
  LANGUAGE_MARKER_FILES,
} from "../../io/project-languages.js";

export type StackDomain = "backend" | "frontend" | "mobile";

export interface StackPart {
  /** Folder of the part, from the root; "." is the root itself. */
  path: string;
  language: string;
  framework: string | null;
  /** The skill whose `stack/` folder `/stack-set` writes for it. */
  skill: string;
  /** The files that gave the answer, from the root. */
  from: string[];
  /** What else the manifests say, such as the test runner or the ORM. */
  details: Record<string, string | string[]>;
}

export interface StackCandidate extends StackPart {
  domain: StackDomain;
}

export interface StackDetection {
  backend: StackPart[];
  frontend: StackPart[];
  mobile: StackPart[];
  /** Folders without one clear answer, with what would fit. */
  unsure: { path: string; reason: string; candidates: StackCandidate[] }[];
}

type Ecosystem =
  | "node"
  | "python"
  | "rust"
  | "go"
  | "jvm"
  | "elixir"
  | "ruby"
  | "php"
  | "dotnet"
  | "swift"
  | "dart";

interface Finding {
  domain: StackDomain;
  language: string;
  framework: string | null;
  from: string[];
  details: Record<string, string | string[]>;
  /**
   * A manifest that may be no part at all: `support` only arranges other
   * folders, `plain` is a package without a framework, `library` a Dart
   * package without Flutter.
   */
  weak?: "support" | "plain" | "library";
  /** Why this answer alone is not enough. */
  doubt?: string;
}

interface Project {
  root: string;
  files: string[];
  read: (file: string) => string;
}

const LANGUAGE_ECOSYSTEM: Record<string, Ecosystem> = {
  typescript: "node",
  python: "python",
  dart: "dart",
  rust: "rust",
  go: "go",
  swift: "swift",
  kotlin: "jvm",
  java: "jvm",
  ruby: "ruby",
  php: "php",
  elixir: "elixir",
};

/** The marker files of `project-languages`, and the manifests it has no use for. */
const MANIFESTS = new Map<string, Ecosystem>([
  ...Object.entries(LANGUAGE_MARKER_FILES).flatMap(([language, names]) => {
    const ecosystem = LANGUAGE_ECOSYSTEM[language];
    return ecosystem
      ? names
          .filter((name) => name !== ".ruby-version")
          .map((name): [string, Ecosystem] => [name, ecosystem])
      : [];
  }),
  ["angular.json", "node"],
  ["Podfile", "swift"],
]);

const MANIFEST_PATTERNS: [RegExp, Ecosystem][] = [
  [/^(?:next|nuxt|svelte)\.config\.[cm]?[jt]s$/, "node"],
  [/\.(?:csproj|sln)$/, "dotnet"],
];

/** Test data carries manifests that are not parts of the project. */
const SKIPPED = new Set([
  ...IGNORED_DIRS,
  "__fixtures__",
  "__mocks__",
  "__tests__",
  "fixtures",
  "testdata",
]);

/** Source files read per part to tell UI kits and libraries apart. */
const MAX_SOURCES = 300;

type Folders = Map<string, Map<Ecosystem, string[]>>;

const nameOf = (file: string) => file.slice(file.lastIndexOf("/") + 1);
const dirOf = (file: string) =>
  file.includes("/") ? file.slice(0, file.lastIndexOf("/")) : ".";
const below = (folder: string, name: string) =>
  folder === "." ? name : `${folder}/${name}`;
const isUnder = (path: string, folder: string) =>
  folder === "." ? path !== "." : path.startsWith(`${folder}/`);

function findManifests({ root, files }: Project): Folders {
  const folders: Folders = new Map();
  const add = (folder: string, ecosystem: Ecosystem, file: string) => {
    const found = folders.get(folder) ?? new Map<Ecosystem, string[]>();
    folders.set(folder, found);
    const list = found.get(ecosystem) ?? [];
    found.set(ecosystem, list);
    if (!list.includes(file)) list.push(file);
  };
  for (const file of files) {
    const segments = file.split("/");
    // An Xcode project is a folder; the part is the folder around it.
    const bundle = segments.findIndex((segment) =>
      /\.xc(?:odeproj|workspace)$/.test(segment),
    );
    if (bundle !== -1 && existsSync(join(root, file))) {
      add(
        segments.slice(0, bundle).join("/") || ".",
        "swift",
        segments.slice(0, bundle + 1).join("/"),
      );
      continue;
    }
    const name = nameOf(file);
    const ecosystem =
      MANIFESTS.get(name) ??
      MANIFEST_PATTERNS.find(([pattern]) => pattern.test(name))?.[1];
    if (ecosystem && existsSync(join(root, file)))
      add(dirOf(file), ecosystem, file);
  }
  return folders;
}

/** Whether the folder's manifest makes the folders below it its modules. */
function holdsModules(
  ecosystem: Ecosystem,
  files: string[],
  read: Project["read"],
): boolean {
  const manifest = (name: RegExp, content?: RegExp) =>
    files.some(
      (file) =>
        name.test(nameOf(file)) && (!content || content.test(read(file))),
    );
  switch (ecosystem) {
    case "jvm":
      return (
        manifest(/^settings\.gradle(?:\.kts)?$/) ||
        manifest(/^pom\.xml$/, /<modules>/)
      );
    case "rust":
      return manifest(/^Cargo\.toml$/, /^\[workspace\]/m);
    case "dotnet":
      return manifest(/\.sln$/);
    case "elixir":
      return manifest(/^mix\.exs$/, /\bapps_path\b/);
    case "swift":
      return true;
    default:
      return false;
  }
}

function mergeModules(folders: Folders, read: Project["read"]): void {
  const depth = (path: string) => (path === "." ? 0 : path.split("/").length);
  const paths = [...folders.keys()].sort((a, b) => depth(a) - depth(b));
  for (const path of paths) {
    for (const [ecosystem, files] of [...(folders.get(path) ?? [])]) {
      const container = paths.find((other) => {
        const held = folders.get(other)?.get(ecosystem);
        return (
          held && isUnder(path, other) && holdsModules(ecosystem, held, read)
        );
      });
      if (!container) continue;
      folders
        .get(container)
        ?.get(ecosystem)
        ?.push(...files);
      folders.get(path)?.delete(ecosystem);
    }
  }
}

interface PackageJson {
  dependencies?: Record<string, string>;
  devDependencies?: Record<string, string>;
  workspaces?: unknown;
}

function isFlutter(pubspec: string): boolean {
  return /sdk:\s*["']?flutter\b/.test(pubspec) || /^flutter:/m.test(pubspec);
}

/** `android/`, `ios/` and the like of a Flutter or React Native app are its shells. */
function dropHostShells(folders: Folders, read: Project["read"]): void {
  for (const [path, found] of [...folders]) {
    const pubspec = found.get("dart")?.[0];
    const manifest = found
      .get("node")
      ?.find((file) => nameOf(file) === "package.json");
    const shells =
      pubspec && isFlutter(read(pubspec))
        ? ["android", "ios", "macos", "windows", "linux"]
        : manifest && /"react-native"\s*:/.test(read(manifest))
          ? ["android", "ios"]
          : [];
    for (const shell of shells) {
      const prefix = below(path, shell);
      for (const other of [...folders.keys()])
        if (other === prefix || isUnder(other, prefix)) folders.delete(other);
    }
  }
}

/** `[dependency, what to call it]` */
type Names = [string, string][];

function named(
  table: Names,
  has: (name: string) => boolean,
): string | undefined {
  const found = table.filter(([name]) => has(name)).map(([, label]) => label);
  return [...new Set(found)].join(", ") || undefined;
}

function compact(
  details: Record<string, string | string[] | undefined>,
): Record<string, string | string[]> {
  return Object.fromEntries(
    Object.entries(details).filter(([, value]) => value && value.length > 0),
  ) as Record<string, string | string[]>;
}

const LOCKFILES: Names = [
  ["bun.lock", "bun"],
  ["bun.lockb", "bun"],
  ["pnpm-lock.yaml", "pnpm"],
  ["yarn.lock", "yarn"],
  ["package-lock.json", "npm"],
];

/** The nearest lockfile, from the part's folder up to the root. */
function packageManager(root: string, folder: string): string | undefined {
  for (let current = folder; ; current = dirOf(current)) {
    const found = LOCKFILES.find(([file]) =>
      existsSync(join(root, below(current, file))),
    );
    if (found) return found[1];
    if (current === ".") return undefined;
  }
}

/** Contents of the part's source files with one of the endings. */
function sources(
  { files, read }: Project,
  folder: string,
  ending: RegExp,
): string[] {
  return files
    .filter(
      (file) =>
        (folder === "." || isUnder(file, folder)) && ending.test(nameOf(file)),
    )
    .slice(0, MAX_SOURCES)
    .map(read);
}

const NODE_SERVERS: Names = [
  ["@nestjs/core", "nestjs"],
  ["express", "express"],
  ["hono", "hono"],
  ["fastify", "fastify"],
  ["koa", "koa"],
];

function nodeFindings(
  project: Project,
  folder: string,
  files: string[],
): Finding[] {
  const manifest = files.find((file) => nameOf(file) === "package.json");
  let pkg: PackageJson = {};
  if (manifest) {
    try {
      pkg = JSON.parse(project.read(manifest));
    } catch {
      return [
        {
          domain: "backend",
          language: "javascript",
          framework: null,
          from: [manifest],
          details: {},
          doubt: "package.json is not valid JSON",
        },
      ];
    }
  }
  const versions = { ...pkg.dependencies, ...pkg.devDependencies };
  const has = (name: string) => name in versions;
  const config = (framework: string) =>
    files.some((file) => nameOf(file).startsWith(`${framework}.config.`));
  const language =
    has("typescript") ||
    files.some((file) =>
      /^deno\.json$|\.config\.[cm]?ts$/.test(nameOf(file)),
    ) ||
    existsSync(join(project.root, below(folder, "tsconfig.json")))
      ? "typescript"
      : "javascript";
  const manager = packageManager(project.root, folder);
  const test = named(
    [
      ["vitest", "vitest"],
      ["jest", "jest"],
      ["mocha", "mocha"],
      ["jasmine-core", "jasmine-karma"],
      ["karma", "jasmine-karma"],
    ],
    has,
  );
  const state = named(
    [
      ["zustand", "zustand"],
      ["@reduxjs/toolkit", "redux-toolkit"],
      ["jotai", "jotai"],
      ["mobx", "mobx"],
      ["pinia", "pinia"],
    ],
    has,
  );
  const part = { language, from: files };

  if (has("react-native"))
    return [
      {
        ...part,
        domain: "mobile",
        framework: "react-native",
        details: compact({
          version: versions["react-native"],
          expo: has("expo") ? "yes" : undefined,
          packageManager: manager,
          state,
          test,
        }),
      },
    ];

  const frontends: [framework: string, dependency: string][] = [];
  if (
    files.some((file) => nameOf(file) === "angular.json") ||
    ["@angular/core", "@angular/cli", "@angular/build"].some(has)
  )
    frontends.push(["angular", "@angular/core"]);
  if (config("next") || has("next")) frontends.push(["nextjs", "next"]);
  if (config("nuxt") || has("nuxt")) frontends.push(["nuxt", "nuxt"]);
  else if (has("vue")) frontends.push(["vue", "vue"]);
  if (has("@sveltejs/kit")) frontends.push(["sveltekit", "@sveltejs/kit"]);
  else if (config("svelte") || has("svelte"))
    frontends.push(["svelte", "svelte"]);
  if (frontends.length === 0 && has("react") && has("react-dom"))
    frontends.push(["react", "react"]);

  const orm = named(
    [
      ["@prisma/client", "prisma"],
      ["prisma", "prisma"],
      ["drizzle-orm", "drizzle"],
      ["typeorm", "typeorm"],
      ["sequelize", "sequelize"],
      ["@mikro-orm/core", "mikro-orm"],
      ["mongoose", "mongoose"],
      ["kysely", "kysely"],
    ],
    has,
  );
  const backend = {
    ...part,
    domain: "backend" as const,
    details: compact({
      packageManager: manager,
      orm,
      validation: named(
        [
          ["zod", "zod"],
          ["class-validator", "class-validator"],
          ["valibot", "valibot"],
          ["joi", "joi"],
          ["yup", "yup"],
          ["ajv", "ajv"],
          ["@sinclair/typebox", "typebox"],
        ],
        has,
      ),
      migration: named(
        [
          ["prisma", "prisma migrate"],
          ["drizzle-kit", "drizzle-kit"],
          ["typeorm", "typeorm migrations"],
          ["sequelize-cli", "sequelize-cli"],
          ["knex", "knex"],
        ],
        has,
      ),
      test,
    }),
  };
  const servers = NODE_SERVERS.filter(([name]) => has(name)).map(
    ([, label]) => label,
  );
  // NestJS runs on Express or Fastify, so those stand for it.
  const apis: Finding[] = (
    servers.includes("nestjs") ? ["nestjs"] : servers
  ).map((framework) => ({ ...backend, framework }));

  if (frontends.length === 0) {
    if (apis.length > 0) return apis;
    const workspace =
      pkg.workspaces !== undefined ||
      existsSync(join(project.root, below(folder, "pnpm-workspace.yaml")));
    const configOnly = files.every((file) => nameOf(file) === "tsconfig.json");
    return [
      {
        ...backend,
        framework: null,
        weak: configOnly || workspace ? "support" : "plain",
      },
    ];
  }

  const components = existsSync(
    join(project.root, below(folder, "components.json")),
  );
  const spartan = Object.keys(versions).some((name) =>
    name.startsWith("@spartan-ng/"),
  );
  const ui = spartan
    ? "spartan-ui"
    : (named(
        [
          ["@angular/material", "angular-material"],
          ["primeng", "primeng"],
          ["@mui/material", "mui"],
          ["antd", "antd"],
          ["@chakra-ui/react", "chakra-ui"],
          ["@mantine/core", "mantine"],
          ["vuetify", "vuetify"],
          ["primevue", "primevue"],
        ],
        has,
      ) ?? (components ? "shadcn-ui" : "none"));
  const tailwind = versions.tailwindcss?.match(/\d+/)?.[0];
  const styling = has("tailwindcss")
    ? `tailwindcss${tailwind ? `-v${tailwind}` : ""}`
    : has("sass") ||
        project.files.some(
          (file) =>
            (folder === "." || isUnder(file, folder)) && file.endsWith(".scss"),
        )
      ? "scss"
      : undefined;
  const webParts = frontends.map(([framework, dependency]): Finding => {
    const angular = framework === "angular";
    const rxjs =
      angular &&
      sources(project, folder, /(?<!\.spec)\.ts$/).some((source) =>
        /from\s+["']rxjs["'/]/.test(source),
      );
    return {
      ...part,
      language: angular ? "typescript" : language,
      domain: "frontend",
      framework,
      details: compact({
        version: versions[dependency],
        packageManager: manager,
        ui,
        styling,
        state: angular
          ? named(
              [
                ["@ngrx/store", "ngrx"],
                ["@ngrx/signals", "ngrx-signals"],
              ],
              has,
            )
          : state,
        async: angular ? (rxjs ? "rxjs" : "signals-only") : undefined,
        test,
      }),
    };
  });
  // A server beside the pages is a second answer. Next.js, Nuxt and SvelteKit
  // bring their own, and Express alone is how many pages are rendered.
  const ownServer = frontends.some(([framework]) =>
    ["nextjs", "nuxt", "sveltekit"].includes(framework),
  );
  const second = !ownServer && (servers.includes("nestjs") || Boolean(orm));
  return second ? [...webParts, ...apis] : webParts;
}

/** Dependency names of a Python project, whichever file lists them. */
function pythonNames(files: string[], read: Project["read"]): Set<string> {
  const names = new Set<string>();
  const add = (name: string | undefined) => {
    if (name) names.add(name.toLowerCase().replace(/[_.]/g, "-"));
  };
  for (const file of files) {
    const text = read(file);
    if (nameOf(file) === "requirements.txt") {
      for (const match of text.matchAll(/^\s*([A-Za-z0-9][\w.-]*)/gm))
        add(match[1]);
      continue;
    }
    for (const match of text.matchAll(/"([^"\n]*)"|'([^'\n]*)'/g))
      add(
        (match[1] ?? match[2])?.match(
          /^\s*([A-Za-z0-9][\w.-]*)\s*(?:$|[[<>=!~;@(])/,
        )?.[1],
      );
    for (const match of text.matchAll(
      /^\s*["']?([A-Za-z0-9][\w.-]*)["']?\s*=/gm,
    ))
      add(match[1]);
  }
  return names;
}

function pythonFindings(project: Project, files: string[]): Finding[] {
  const names = pythonNames(files, project.read);
  const has = (name: string) => names.has(name);
  const part = {
    domain: "backend" as const,
    language: "python",
    from: files,
    details: compact({
      orm: named(
        [
          ["advanced-alchemy", "advanced-alchemy"],
          ["sqlalchemy", "sqlalchemy"],
          ["sqlmodel", "sqlmodel"],
          ["tortoise-orm", "tortoise-orm"],
          ["peewee", "peewee"],
          ["django", "django-orm"],
        ],
        has,
      ),
      validation: named(
        [
          ["pydantic", "pydantic"],
          ["msgspec", "msgspec"],
          ["marshmallow", "marshmallow"],
        ],
        has,
      ),
      migration: named(
        [
          ["alembic", "alembic"],
          ["advanced-alchemy", "alembic"],
          ["django", "django migrations"],
        ],
        has,
      ),
      test: named([["pytest", "pytest"]], has),
    }),
  };
  const frameworks = ["litestar", "fastapi", "django", "flask"].filter(has);
  if (frameworks.length > 0)
    return frameworks.map((framework) => ({ ...part, framework }));
  const workspace = files.some((file) =>
    /^\[tool\.uv\.workspace\]/m.test(project.read(file)),
  );
  return [
    { ...part, framework: null, weak: workspace ? "support" : undefined },
  ];
}

function rustFindings(
  project: Project,
  folder: string,
  files: string[],
): Finding[] {
  const text = files.map(project.read).join("\n");
  const names = new Set(
    [
      ...text.matchAll(
        /^\s*([\w-]+)\s*(?:=|\.(?:workspace|version|features))/gm,
      ),
      ...text.matchAll(/^\[(?:[\w.-]+\.)?(?:dev-)?dependencies\.([\w-]+)\]/gm),
    ].map((match) => match[1]),
  );
  const has = (name: string) => names.has(name);
  const migrations = project.files.some(
    (file) =>
      (folder === "." || isUnder(file, folder)) &&
      /(?:^|\/)migrations\/[^/]+\.sql$/.test(file),
  );
  const part = {
    domain: "backend" as const,
    language: "rust",
    from: files,
    details: compact({
      orm: named(
        [
          ["sqlx", "sqlx"],
          ["sea-orm", "sea-orm"],
          ["diesel", "diesel"],
        ],
        has,
      ),
      validation: named(
        [
          ["validator", "validator"],
          ["garde", "garde"],
        ],
        has,
      ),
      migration:
        named(
          [
            ["sea-orm-migration", "sea-orm-migration"],
            ["diesel_migrations", "diesel_migrations"],
          ],
          has,
        ) ?? (has("sqlx") && migrations ? "sqlx migrate" : undefined),
      test: "cargo test",
    }),
  };
  const frameworks = ["axum", "actix-web", "rocket"].filter(has);
  return frameworks.length > 0
    ? frameworks.map((framework) => ({ ...part, framework }))
    : [{ ...part, framework: null }];
}

function androidDetails(
  project: Project,
  folder: string,
  files: string[],
  text: string,
): Record<string, string | string[]> {
  const has = (pattern: RegExp) => pattern.test(text);
  const layouts = project.files.some(
    (file) =>
      (folder === "." || isUnder(file, folder)) &&
      /\/res\/layout[^/]*\/[^/]+\.xml$/.test(file),
  );
  const engine = text.match(/ktor-client-(okhttp|android|cio)\b/)?.[1];
  const http = has(/ktor-client/)
    ? `ktor-client${engine ? ` (engine: ${engine})` : ""}`
    : has(/com\.squareup\.retrofit2/)
      ? "retrofit"
      : has(/com\.squareup\.okhttp3/)
        ? "okhttp"
        : undefined;
  const generator = has(/openApiGenerate/) && has(/org\.openapi\.generator/);
  const option = (name: string) =>
    generator
      ? text.match(
          new RegExp(
            `\\b${name}\\b\\s*(?:\\.set\\(\\s*|=\\s*)["']([^"']+)["']`,
          ),
        )?.[1]
      : undefined;
  const modules = files
    .filter((file) => /^settings\.gradle(?:\.kts)?$/.test(nameOf(file)))
    .flatMap((file) => [
      ...project.read(file).matchAll(/^\s*include\b([^\n]*)/gm),
    ])
    .flatMap((match) => [...(match[1] ?? "").matchAll(/["']:?([^"']+)["']/g)])
    .map((match) => match[1] as string);
  return compact({
    ui: has(/org\.jetbrains\.kotlin\.plugin\.compose|androidx\.compose/)
      ? "compose"
      : layouts
        ? "views"
        : "compose",
    di: has(/dagger\.hilt|hilt-android/)
      ? "hilt"
      : has(/io\.insert-koin/)
        ? "koin"
        : undefined,
    http,
    storage: named(
      [
        ["androidx.room", "room"],
        ["androidx.datastore", "datastore"],
      ],
      (name) => text.includes(name),
    ),
    apiGenerator: generator ? "openapi-generator" : undefined,
    generatorName: option("generatorName"),
    library: option("library"),
    apiSpec: option("inputSpec"),
    apiPackage: option("apiPackage"),
    modelPackage: option("modelPackage"),
    modules,
    test: has(/junit/i) ? "junit" : undefined,
  });
}

function jvmFindings(
  project: Project,
  folder: string,
  files: string[],
): Finding[] {
  const catalog = below(folder, "gradle/libs.versions.toml");
  const text = [...files, catalog].map(project.read).join("\n");
  const kotlin =
    /org\.jetbrains\.kotlin|\bkotlin\(/.test(text) ||
    project.files.some(
      (file) =>
        (folder === "." || isUnder(file, folder)) && file.endsWith(".kt"),
    );
  const part = { language: kotlin ? "kotlin" : "java", from: files };
  const application = /com\.android\.application/.test(text);
  if (application || /com\.android\.library/.test(text))
    return [
      {
        ...part,
        domain: "mobile",
        framework: "android",
        details: androidDetails(project, folder, files, text),
        doubt: application
          ? undefined
          : "an Android library without an application module",
      },
    ];
  const has = (name: string) => text.includes(name);
  const backend = {
    ...part,
    domain: "backend" as const,
    details: compact({
      orm: named(
        [
          ["spring-boot-starter-data-jpa", "spring-data-jpa"],
          ["hibernate-core", "hibernate"],
          ["jooq", "jooq"],
          ["org.jetbrains.exposed", "exposed"],
        ],
        has,
      ),
      validation: named(
        [
          ["spring-boot-starter-validation", "bean validation"],
          ["hibernate-validator", "bean validation"],
        ],
        has,
      ),
      migration: named(
        [
          ["flyway", "flyway"],
          ["liquibase", "liquibase"],
        ],
        has,
      ),
      test: named([["junit", "junit"]], has),
    }),
  };
  const frameworks = [
    /spring-boot|org\.springframework\.boot/.test(text) && "spring-boot",
    /quarkus/.test(text) && "quarkus",
  ].filter((framework): framework is string => Boolean(framework));
  return frameworks.length > 0
    ? frameworks.map((framework) => ({ ...backend, framework }))
    : [{ ...backend, framework: null }];
}

function swiftFindings(
  project: Project,
  folder: string,
  files: string[],
): Finding[] {
  const code = sources(project, folder, /\.swift$/);
  const imports = (module: string) =>
    code.some((source) =>
      new RegExp(`^\\s*(?:@testable\\s+)?import ${module}\\b`, "m").test(
        source,
      ),
    );
  const manifests = files
    .map((file) =>
      project.read(
        file.endsWith(".xcodeproj") ? `${file}/project.pbxproj` : file,
      ),
    )
    .join("\n");
  const framework =
    manifests.includes("SwiftUI") || imports("SwiftUI") || !imports("UIKit")
      ? "swiftui"
      : "uikit";
  return [
    {
      domain: "mobile",
      language: "swift",
      framework,
      from: files,
      details: compact({
        ui: framework,
        apiGenerator: manifests.includes("swift-openapi-generator")
          ? "swift-openapi-generator"
          : undefined,
        apiSpec: project.files.find(
          (file) =>
            (folder === "." || isUnder(file, folder)) &&
            /^openapi\.(?:ya?ml|json)$/.test(nameOf(file)),
        ),
        test: imports("XCTest")
          ? "XCTest"
          : imports("Testing")
            ? "swift-testing"
            : undefined,
      }),
    },
  ];
}

function dartFindings(project: Project, files: string[]): Finding[] {
  const pubspec = files.map(project.read).join("\n");
  const part = { domain: "mobile" as const, language: "dart", from: files };
  if (!isFlutter(pubspec))
    return [
      {
        ...part,
        framework: null,
        details: {},
        weak: /^workspace:/m.test(pubspec) ? "support" : "library",
      },
    ];
  const has = (name: string) =>
    new RegExp(`^\\s+${name}\\s*:`, "m").test(pubspec);
  return [
    {
      ...part,
      framework: "flutter",
      details: compact({
        sdk: pubspec.match(
          /^environment:\s*\n(?:[ \t]+.*\n)*?[ \t]+sdk:\s*["']?([^"'\n]+)/m,
        )?.[1],
        state: named(
          [
            ["flutter_riverpod", "riverpod"],
            ["hooks_riverpod", "riverpod"],
            ["flutter_bloc", "bloc"],
            ["provider", "provider"],
          ],
          has,
        ),
        test: has("flutter_test") ? "flutter_test" : undefined,
      }),
    },
  ];
}

function findingsOf(
  project: Project,
  folder: string,
  ecosystem: Ecosystem,
  files: string[],
): Finding[] {
  const plain = (language: string, test?: string): Finding[] => [
    {
      domain: "backend",
      language,
      framework: null,
      from: files,
      details: compact({ test }),
    },
  ];
  switch (ecosystem) {
    case "node":
      return nodeFindings(project, folder, files);
    case "python":
      return pythonFindings(project, files);
    case "rust":
      return rustFindings(project, folder, files);
    case "jvm":
      return jvmFindings(project, folder, files);
    case "swift":
      return swiftFindings(project, folder, files);
    case "dart":
      return dartFindings(project, files);
    case "go":
      return plain("go", "go test");
    case "elixir":
      return plain("elixir", "mix test");
    case "ruby":
      return plain("ruby");
    case "php":
      return plain("php");
    case "dotnet":
      return plain("csharp", "dotnet test");
  }
}

/** A Gemfile that only brings fastlane or CocoaPods is a tool of the app beside it. */
function isToolingGemfile(finding: Finding, project: Project): boolean {
  if (finding.language !== "ruby") return false;
  const gems = finding.from.map(project.read).join("\n");
  return (
    /gem\s+["'](?:fastlane|cocoapods)["']/.test(gems) &&
    !/gem\s+["'](?:rails|sinatra)["']/.test(gems)
  );
}

function skillOf(root: string, finding: Finding): string {
  if (finding.domain === "backend") return "oma-backend";
  if (finding.domain === "mobile") return "oma-mobile";
  return finding.framework === "angular" &&
    existsSync(join(root, ".agents/skills/angular-developer"))
    ? "angular-developer"
    : "oma-frontend";
}

/**
 * The backend, frontend and mobile parts of the project below `root`, from the
 * manifests of every folder. It reads files and runs `git ls-files`.
 */
export function detectStack(root: string): StackDetection {
  const project: Project = {
    root,
    files: listedFiles(root, SKIPPED).sort(),
    read: (file) => {
      try {
        return readFileSync(join(root, file), "utf-8");
      } catch {
        return "";
      }
    },
  };
  const folders = findManifests(project);
  dropHostShells(folders, project.read);
  mergeModules(folders, project.read);

  const found = [...folders]
    .map(([path, ecosystems]) => {
      let findings = [...ecosystems].flatMap(([ecosystem, files]) =>
        findingsOf(project, path, ecosystem, files),
      );
      if (findings.some((finding) => finding.domain === "mobile"))
        findings = findings.filter(
          (finding) => !isToolingGemfile(finding, project),
        );
      return { path, findings };
    })
    .filter(({ findings }) => findings.length > 0)
    .sort((a, b) => a.path.localeCompare(b.path));

  const all = found.flatMap(({ findings }) => findings);
  const hasParts = all.some((finding) => finding.weak !== "support");
  const hasFlutter = all.some((finding) => finding.framework === "flutter");
  const result: StackDetection = {
    backend: [],
    frontend: [],
    mobile: [],
    unsure: [],
  };

  for (const { path, findings } of found) {
    const answers = findings.filter(
      (finding) =>
        !(finding.weak === "support" && hasParts) &&
        !(finding.weak === "library" && hasFlutter),
    );
    const [first] = answers;
    if (!first) continue;
    const candidates: StackCandidate[] = answers.map((finding) => ({
      domain: finding.domain,
      path,
      language: finding.language,
      framework: finding.framework,
      skill: skillOf(root, finding),
      from: finding.from,
      details: finding.details,
    }));

    let reason = first.doubt;
    if (answers.length > 1)
      reason = `more than one answer: ${answers
        .map(
          (finding) =>
            `${[finding.language, finding.framework].filter(Boolean).join("/")} from ${finding.from.map(nameOf).join(", ")}`,
        )
        .join("; ")}`;
    else if (first.weak === "library")
      reason = "a Dart package without the Flutter SDK";
    else if (
      first.weak === "plain" &&
      found.some(
        (other) =>
          other.path !== path &&
          other.findings.some((finding) => finding.weak !== "support"),
      )
    )
      reason =
        "package.json names no web, mobile or server framework: a library, tooling or a plain backend";

    if (reason) {
      result.unsure.push({ path, reason, candidates });
      continue;
    }
    const [{ domain, ...part }] = candidates as [StackCandidate];
    result[domain].push(part);
  }
  return result;
}
