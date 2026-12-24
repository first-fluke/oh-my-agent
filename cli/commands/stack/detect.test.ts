import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { Command } from "commander";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { registerStack } from "./command.js";
import { detectStack } from "./detect.js";

let root: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "oma-stack-detect-"));
});

afterEach(() => {
  vi.restoreAllMocks();
  rmSync(root, { recursive: true, force: true });
});

function write(files: Record<string, string>): void {
  for (const [file, content] of Object.entries(files)) {
    mkdirSync(dirname(join(root, file)), { recursive: true });
    writeFileSync(join(root, file), content);
  }
}

const dependencies = (...names: string[]) =>
  JSON.stringify({
    dependencies: Object.fromEntries(names.map((name) => [name, "^1.0.0"])),
  });

describe("one manifest", () => {
  it.each<[string, string, string, string, string | null]>([
    [
      "pyproject.toml",
      '[project]\nname = "api"\ndependencies = ["fastapi[standard]>=0.115"]\n',
      "backend",
      "python",
      "fastapi",
    ],
    [
      "pyproject.toml",
      '[tool.poetry.dependencies]\nlitestar = "^2.0"\n',
      "backend",
      "python",
      "litestar",
    ],
    ["requirements.txt", "Django==5.2\n", "backend", "python", "django"],
    ["Pipfile", '[packages]\nflask = "*"\n', "backend", "python", "flask"],
    [
      "setup.py",
      "setup(install_requires=['flask>=3'])\n",
      "backend",
      "python",
      "flask",
    ],
    [
      "package.json",
      dependencies("@nestjs/core", "express", "typescript"),
      "backend",
      "typescript",
      "nestjs",
    ],
    [
      "package.json",
      dependencies("express"),
      "backend",
      "javascript",
      "express",
    ],
    ["package.json", dependencies("hono"), "backend", "javascript", "hono"],
    ["package.json", "{}", "backend", "javascript", null],
    ["tsconfig.json", "{}", "backend", "typescript", null],
    ["deno.json", "{}", "backend", "typescript", null],
    ["Cargo.toml", '[dependencies]\naxum = "0.8"\n', "backend", "rust", "axum"],
    [
      "Cargo.toml",
      "[dependencies]\nactix-web.workspace = true\n",
      "backend",
      "rust",
      "actix-web",
    ],
    [
      "Cargo.toml",
      '[dependencies.rocket]\nversion = "0.5"\n',
      "backend",
      "rust",
      "rocket",
    ],
    [
      "pom.xml",
      "<artifactId>spring-boot-starter-web</artifactId>",
      "backend",
      "java",
      "spring-boot",
    ],
    [
      "build.gradle",
      "plugins { id 'io.quarkus' }",
      "backend",
      "java",
      "quarkus",
    ],
    [
      "build.gradle.kts",
      'plugins {\n  kotlin("jvm")\n  id("org.springframework.boot")\n}\n',
      "backend",
      "kotlin",
      "spring-boot",
    ],
    ["go.mod", "module example.com/api\n", "backend", "go", null],
    [
      "mix.exs",
      "defmodule Api.MixProject do\nend\n",
      "backend",
      "elixir",
      null,
    ],
    ["Gemfile", 'gem "rails"\n', "backend", "ruby", null],
    ["composer.json", "{}", "backend", "php", null],
    ["Api.csproj", "<Project />", "backend", "csharp", null],
    ["Api.sln", "", "backend", "csharp", null],
    ["angular.json", "{}", "frontend", "typescript", "angular"],
    [
      "package.json",
      dependencies("@angular/core"),
      "frontend",
      "typescript",
      "angular",
    ],
    [
      "package.json",
      dependencies("@angular/cli"),
      "frontend",
      "typescript",
      "angular",
    ],
    [
      "package.json",
      dependencies("@angular/build"),
      "frontend",
      "typescript",
      "angular",
    ],
    ["next.config.js", "", "frontend", "javascript", "nextjs"],
    ["next.config.mjs", "", "frontend", "javascript", "nextjs"],
    ["next.config.ts", "", "frontend", "typescript", "nextjs"],
    ["package.json", dependencies("next"), "frontend", "javascript", "nextjs"],
    [
      "package.json",
      dependencies("react", "react-dom"),
      "frontend",
      "javascript",
      "react",
    ],
    ["nuxt.config.ts", "", "frontend", "typescript", "nuxt"],
    ["package.json", dependencies("nuxt"), "frontend", "javascript", "nuxt"],
    ["package.json", dependencies("vue"), "frontend", "javascript", "vue"],
    ["svelte.config.js", "", "frontend", "javascript", "svelte"],
    [
      "package.json",
      dependencies("svelte"),
      "frontend",
      "javascript",
      "svelte",
    ],
    [
      "package.json",
      dependencies("@sveltejs/kit", "svelte"),
      "frontend",
      "javascript",
      "sveltekit",
    ],
    [
      "Package.swift",
      "// swift-tools-version:6.0\n",
      "mobile",
      "swift",
      "swiftui",
    ],
    ["App.xcodeproj/project.pbxproj", "", "mobile", "swift", "swiftui"],
    [
      "App.xcworkspace/contents.xcworkspacedata",
      "",
      "mobile",
      "swift",
      "swiftui",
    ],
    ["Podfile", "platform :ios, '17.0'\n", "mobile", "swift", "swiftui"],
    [
      "pubspec.yaml",
      "dependencies:\n  flutter:\n    sdk: flutter\n",
      "mobile",
      "dart",
      "flutter",
    ],
    [
      "package.json",
      dependencies("react-native", "react"),
      "mobile",
      "javascript",
      "react-native",
    ],
  ])("$0 -> $2 $3/$4", (file, content, domain, language, framework) => {
    write({ [file]: content });
    const detection = detectStack(root);
    expect(detection.unsure).toEqual([]);
    const parts = [
      ...detection.backend.map((part) => ({ ...part, domain: "backend" })),
      ...detection.frontend.map((part) => ({ ...part, domain: "frontend" })),
      ...detection.mobile.map((part) => ({ ...part, domain: "mobile" })),
    ];
    expect(parts).toMatchObject([
      { domain, language, framework, path: ".", skill: `oma-${domain}` },
    ]);
  });

  it.each(["tsconfig.app.json", "tsconfig.spec.json"])(
    "%s alone is no sign of anything",
    (file) => {
      write({ [file]: "{}" });
      expect(detectStack(root)).toEqual({
        backend: [],
        frontend: [],
        mobile: [],
        unsure: [],
      });
    },
  );
});

describe("a repository with several projects", () => {
  it("answers for each part and leaves out the shells of a Flutter app", () => {
    write({
      "package.json": JSON.stringify({ workspaces: ["apps/*"] }),
      "apps/api/pyproject.toml": '[project]\ndependencies = ["fastapi"]\n',
      "apps/web/package.json": dependencies("next", "react", "react-dom"),
      "apps/web/tsconfig.json": "{}",
      "apps/mobile/pubspec.yaml":
        "dependencies:\n  flutter:\n    sdk: flutter\n",
      "apps/mobile/android/settings.gradle": 'include ":app"\n',
      "apps/mobile/android/app/build.gradle":
        'plugins { id "com.android.application" }\n',
      "apps/mobile/ios/Runner.xcodeproj/project.pbxproj": "",
    });
    const detection = detectStack(root);
    expect(detection.unsure).toEqual([]);
    expect(detection.backend).toMatchObject([
      { path: "apps/api", framework: "fastapi" },
    ]);
    expect(detection.frontend).toMatchObject([
      { path: "apps/web", framework: "nextjs", language: "typescript" },
    ]);
    expect(detection.mobile).toMatchObject([
      { path: "apps/mobile", framework: "flutter" },
    ]);
  });

  it("leaves out the shells of a React Native app", () => {
    write({
      "package.json": dependencies("react-native", "react"),
      "android/settings.gradle": "",
      "android/app/build.gradle": 'plugins { id "com.android.application" }\n',
      "ios/Podfile": "",
    });
    const detection = detectStack(root);
    expect(detection.backend).toEqual([]);
    expect(detection.mobile).toMatchObject([{ framework: "react-native" }]);
    expect(detection.mobile).toHaveLength(1);
  });

  it.each<[string, Record<string, string>]>([
    [
      "a Cargo workspace",
      {
        "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n',
        "crates/a/Cargo.toml": '[dependencies]\naxum = "0.8"\n',
        "crates/b/Cargo.toml": "[dependencies]\n",
      },
    ],
    [
      "Maven modules",
      {
        "pom.xml": "<modules><module>api</module></modules>",
        "api/pom.xml": "<artifactId>spring-boot-starter</artifactId>",
      },
    ],
    ["a .NET solution", { "App.sln": "", "src/Api/Api.csproj": "<Project />" }],
  ])("counts the modules of %s as one part", (_, files) => {
    write(files);
    const detection = detectStack(root);
    expect(detection.unsure).toEqual([]);
    expect(detection.backend).toMatchObject([{ path: "." }]);
    expect(detection.backend).toHaveLength(1);
  });

  it("asks about a package without a framework beside other parts", () => {
    write({
      "go.mod": "module example.com/api\n",
      "tools/package.json": dependencies("prettier"),
    });
    const detection = detectStack(root);
    expect(detection.backend).toMatchObject([{ path: ".", language: "go" }]);
    expect(detection.unsure).toMatchObject([{ path: "tools" }]);
  });
});

describe("no clear answer", () => {
  it("names both manifests of one folder", () => {
    write({
      "package.json": dependencies("express"),
      "pyproject.toml": '[project]\ndependencies = ["fastapi"]\n',
    });
    const detection = detectStack(root);
    expect(detection.backend).toEqual([]);
    expect(detection.unsure).toMatchObject([
      {
        path: ".",
        reason:
          "more than one answer: javascript/express from package.json; python/fastapi from pyproject.toml",
        candidates: [{ framework: "express" }, { framework: "fastapi" }],
      },
    ]);
  });

  it.each([["@nestjs/core"], ["express", "@prisma/client"]])(
    "keeps the server %s beside a React app",
    (...server) => {
      write({
        "package.json": dependencies("react", "react-dom", ...server),
      });
      expect(detectStack(root).unsure).toMatchObject([
        { candidates: [{ domain: "frontend" }, { domain: "backend" }] },
      ]);
    },
  );

  it.each([
    ["@angular/core", "@angular/ssr", "express"],
    ["next", "@prisma/client"],
  ])("reads %s with its own server as a frontend", (...names) => {
    write({ "package.json": dependencies(...names) });
    const detection = detectStack(root);
    expect(detection.backend).toEqual([]);
    expect(detection.unsure).toEqual([]);
    expect(detection.frontend).toHaveLength(1);
  });

  it("does not guess from a package.json that does not parse", () => {
    write({ "package.json": "{" });
    expect(detectStack(root).unsure).toMatchObject([
      { reason: "package.json is not valid JSON" },
    ]);
  });

  it("asks about an Android library without an application", () => {
    write({
      "build.gradle.kts": 'plugins { id("com.android.library") }\n',
    });
    expect(detectStack(root).unsure).toMatchObject([
      { candidates: [{ domain: "mobile", framework: "android" }] },
    ]);
  });
});

describe("what the manifests say", () => {
  it("reads an Android app from its Gradle files", () => {
    write({
      "settings.gradle.kts": 'include(":app", ":core:network")\n',
      "gradle/libs.versions.toml":
        '[plugins]\nandroid-application = { id = "com.android.application" }\nkotlin = { id = "org.jetbrains.kotlin.android" }\n',
      "app/build.gradle.kts": [
        "plugins {",
        "  alias(libs.plugins.android.application)",
        '  id("org.jetbrains.kotlin.plugin.compose")',
        '  id("com.google.dagger.hilt.android")',
        '  id("org.openapi.generator")',
        "}",
        "openApiGenerate {",
        '  generatorName.set("kotlin")',
        '  library.set("jvm-ktor")',
        '  inputSpec.set("$rootDir/openapi.yaml")',
        '  apiPackage.set("com.example.api")',
        '  modelPackage = "com.example.model"',
        "}",
        "dependencies {",
        '  implementation("io.ktor:ktor-client-okhttp:3.0.0")',
        '  implementation("androidx.room:room-ktx:2.7.0")',
        '  testImplementation("junit:junit:4.13.2")',
        "}",
      ].join("\n"),
    });
    expect(detectStack(root).mobile).toMatchObject([
      {
        path: ".",
        language: "kotlin",
        framework: "android",
        details: {
          ui: "compose",
          di: "hilt",
          http: "ktor-client (engine: okhttp)",
          storage: "room",
          apiGenerator: "openapi-generator",
          generatorName: "kotlin",
          library: "jvm-ktor",
          apiSpec: "$rootDir/openapi.yaml",
          apiPackage: "com.example.api",
          modelPackage: "com.example.model",
          modules: ["app", "core:network"],
          test: "junit",
        },
      },
    ]);
  });

  it("says views for XML layouts without Compose", () => {
    write({
      "settings.gradle": "include ':app'\n",
      "app/build.gradle": "apply plugin: 'com.android.application'\n",
      "app/src/main/res/layout/main.xml": "<LinearLayout />",
      "app/src/main/java/App.java": "class App {}",
    });
    expect(detectStack(root).mobile).toMatchObject([
      { language: "java", details: { ui: "views" } },
    ]);
  });

  it("tells a UIKit app from a SwiftUI one", () => {
    write({
      "App.xcodeproj/project.pbxproj": "",
      "App/View.swift": "import UIKit\n",
    });
    expect(detectStack(root).mobile).toMatchObject([{ framework: "uikit" }]);
    write({ "App/Main.swift": "import SwiftUI\n" });
    expect(detectStack(root).mobile).toMatchObject([{ framework: "swiftui" }]);
  });

  it("reads an Angular app, its lockfile and its use of RxJS", () => {
    write({
      "bun.lock": "",
      "web/package.json": JSON.stringify({
        dependencies: {
          "@angular/core": "22.0.0",
          "@spartan-ng/brain": "1.0.0",
          rxjs: "7.8.0",
        },
        devDependencies: { tailwindcss: "^4.1.0", vitest: "4.0.0" },
      }),
      "web/src/a.spec.ts": 'import { of } from "rxjs";\n',
    });
    expect(detectStack(root).frontend).toMatchObject([
      {
        path: "web",
        skill: "oma-frontend",
        details: {
          version: "22.0.0",
          packageManager: "bun",
          ui: "spartan-ui",
          styling: "tailwindcss-v4",
          async: "signals-only",
          test: "vitest",
        },
      },
    ]);
    write({
      "web/src/a.service.ts": 'import { map } from "rxjs/operators";\n',
      ".agents/skills/angular-developer/SKILL.md": "",
    });
    expect(detectStack(root).frontend).toMatchObject([
      { skill: "angular-developer", details: { async: "rxjs" } },
    ]);
  });

  it("names the data libraries of a Python API", () => {
    write({
      "pyproject.toml":
        '[project]\ndependencies = ["fastapi", "SQLAlchemy>=2", "pydantic", "alembic"]\n[dependency-groups]\ndev = ["pytest"]\n',
    });
    expect(detectStack(root).backend[0]?.details).toEqual({
      orm: "sqlalchemy",
      validation: "pydantic",
      migration: "alembic",
      test: "pytest",
    });
  });
});

describe("what it does not read", () => {
  it("follows .gitignore and skips dependencies and test data", () => {
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    write({
      ".gitignore": "generated/\nnode_modules/\n",
      "go.mod": "module example.com/api\n",
      "generated/package.json": dependencies("express"),
      "node_modules/left-pad/package.json": "{}",
      "vendor/lib/package.json": "{}",
      "test/fixtures/app/package.json": dependencies("next"),
    });
    const detection = detectStack(root);
    expect(detection.backend).toMatchObject([{ language: "go" }]);
    expect(detection.frontend).toEqual([]);
    expect(detection.unsure).toEqual([]);
  });
});

describe("oma stack detect", () => {
  it("prints the detection of a folder as JSON", async () => {
    write({ "go.mod": "module example.com/api\n" });
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    const program = new Command();
    registerStack(program);
    await program.parseAsync(["stack", "detect", root, "--json"], {
      from: "user",
    });
    expect(JSON.parse(String(log.mock.calls[0]?.[0]))).toMatchObject({
      backend: [{ path: ".", language: "go", from: ["go.mod"] }],
    });
  });
});
