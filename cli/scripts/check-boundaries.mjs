#!/usr/bin/env node
// Enforces CLI architectural boundaries:
// 1. commands/<x> must not import from commands/<y> (except ALLOWED_SHARED / ALLOWED_EDGES).
// 2. Shared layers (io, utils, platform, vendors, state, types, constants) must not import commands/.
// 3. commands/<slice>/command.ts must not import @clack/prompts (wiring only).
// 4. commands/<slice>/<slice>.ts pure flow files must not import @clack/prompts or picocolors.
// 5. .agents/hooks/core/*.ts must remain dependency-free (node:* or local relative imports only).

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import {
  basename,
  dirname,
  extname,
  join,
  relative,
  resolve,
  sep,
} from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "@babel/parser";

const CLI_DIR = join(fileURLToPath(new URL(".", import.meta.url)), "..");
const DEFAULT_HOOKS_CORE_DIR = join(CLI_DIR, "..", ".agents", "hooks", "core");

// Real shared dirs under commands/ that every slice may import.
const ALLOWED_SHARED = new Set(["migrations"]);

// Shared layers below commands/ that must never depend on command slices.
const SHARED_LAYERS = [
  "io",
  "utils",
  "platform",
  "vendors",
  "state",
  "types",
  "constants",
];

const COMMAND_DISALLOWED_UI = new Set(["@clack/prompts"]);
const FLOW_DISALLOWED_UI = new Set(["@clack/prompts", "picocolors"]);

// Sanctioned cross-slice edges, frozen as of 2026-06. Each entry documents an
// intentional command-to-command dependency; do NOT add edges to silence a
// failure — move the shared code to utils/, io/, or platform/ instead.
//
//   doctor -> skills|memory|hook : doctor is the cross-cutting diagnostic
//     surface and reads other slices' check/report APIs (auditSkills,
//     MIN_TASKS, memory status, VARIANT_ROUTES).
//   install -> link, update -> link : install/update finish by running the
//     link flow; link.ts is the single owner of symlink reconciliation.
//   harness -> skills : the harness runner reuses the skill evaluator's
//     dispatch envelope and judge, and the deployment-feedback loop turns
//     captured incidents into skill regression fixtures and runs the skill
//     optimizer (incident-promote, incident-scan, feedback).
//   doctor -> harness : doctor's Evolution note reports the feedback backlog
//     (captured incidents without a fixture, uncaptured failed runs).
const ALLOWED_EDGES = new Set([
  "doctor->skills",
  "doctor->memory",
  "doctor->hook",
  "doctor->harness",
  "harness->skills",
  "install->link",
  "update->link",
]);

function walk(dir) {
  const entries = [];
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    const stat = statSync(full);
    if (stat.isDirectory()) entries.push(...walk(full));
    else if (/\.(ts|tsx|mjs|js)$/.test(name) && !name.endsWith(".d.ts")) {
      entries.push(full);
    }
  }
  return entries;
}

/** Slice name (top-level dir under commands/) for an absolute path, or null. */
function sliceNameOf(commandsDir, absPath) {
  const rel = relative(commandsDir, absPath);
  if (rel.startsWith("..")) return null;
  const head = rel.split(sep)[0] ?? null;
  return head?.includes(".") ? null : head;
}

function moduleSpecifierOf(node) {
  switch (node.type) {
    case "ImportDeclaration":
    case "ExportNamedDeclaration":
    case "ExportAllDeclaration":
    case "ImportExpression":
      return node.source;
    case "TSImportEqualsDeclaration":
      return node.moduleReference.type === "TSExternalModuleReference"
        ? node.moduleReference.expression
        : undefined;
    case "TSImportType":
      // Babel 8 renamed `argument` to `source` (babel/babel#17610).
      return node.source ?? node.argument;
    case "CallExpression":
      return node.callee.type === "Import" ||
        (node.callee.type === "Identifier" && node.callee.name === "require")
        ? node.arguments[0]
        : undefined;
  }
  return undefined;
}

function literalModuleSpecifier(node) {
  if (node?.type === "StringLiteral") return node.value;
  if (node?.type === "TemplateLiteral" && node.expressions.length === 0) {
    return node.quasis[0]?.value.cooked;
  }
  return undefined;
}

export function collectImports(files, parseSource = parse) {
  const imports = new Map();
  // Parse one file at a time in-process. No compiler worker, project graph,
  // emitted code, or IPC lifetime is needed to inspect module specifiers.
  for (const file of files) {
    const extension = extname(file);
    const plugins = [];
    if (extension === ".ts" || extension === ".tsx") plugins.push("typescript");
    if (extension === ".tsx" || extension === ".jsx") plugins.push("jsx");
    let sourceFile;
    try {
      sourceFile = parseSource(readFileSync(file, "utf8"), {
        sourceType: "unambiguous",
        sourceFilename: file,
        plugins,
        createImportExpressions: true,
        attachComment: false,
      });
    } catch (error) {
      throw new Error(`Could not parse ${file}: ${error.message}`, {
        cause: error,
      });
    }
    const specifiers = [];
    const visit = (node) => {
      if (!node || typeof node !== "object" || typeof node.type !== "string")
        return;
      const specifier = literalModuleSpecifier(moduleSpecifierOf(node));
      if (specifier !== undefined) specifiers.push(specifier);
      for (const child of Object.values(node)) {
        if (Array.isArray(child)) {
          for (const element of child) visit(element);
        } else {
          visit(child);
        }
      }
    };
    visit(sourceFile);
    imports.set(file, specifiers);
  }
  return imports;
}

function isTestFile(file) {
  return /\.test\.(ts|tsx|mjs|js)$/.test(file);
}

function resolveProjectImport(cliDir, file, imp) {
  if (imp.startsWith(".")) return resolve(dirname(file), imp);
  if (imp.startsWith("@cli/"))
    return resolve(cliDir, imp.slice("@cli/".length));
  return null;
}

function isInsideDir(parentDir, targetPath) {
  const rel = relative(parentDir, targetPath);
  return rel === "" || (!rel.startsWith("..") && !rel.startsWith(sep));
}

export function findBoundaryViolations({
  cliDir = CLI_DIR,
  commandsDir = join(cliDir, "commands"),
  hooksCoreDir = cliDir === CLI_DIR ? DEFAULT_HOOKS_CORE_DIR : undefined,
} = {}) {
  const violations = [];

  if (existsSync(commandsDir)) {
    const commandFiles = walk(commandsDir);
    const commandImports = collectImports(commandFiles);

    for (const file of commandFiles) {
      const slice = sliceNameOf(commandsDir, file);
      if (!slice) continue;
      const relInSlice = relative(join(commandsDir, slice), file);
      const isCommandWiring = !isTestFile(file) && relInSlice === "command.ts";
      const isPureFlow = !isTestFile(file) && relInSlice === `${slice}.ts`;

      for (const imp of commandImports.get(file) ?? []) {
        if (isCommandWiring && COMMAND_DISALLOWED_UI.has(imp)) {
          violations.push(
            `${relative(cliDir, file)} -> ${imp} (command.ts must not import interactive UI)`,
          );
          continue;
        }
        if (isPureFlow && FLOW_DISALLOWED_UI.has(imp)) {
          violations.push(
            `${relative(cliDir, file)} -> ${imp} (pure flow must not import UI packages)`,
          );
          continue;
        }

        // Resolve the import to an absolute path: relative specifiers against the
        // importing file's directory, @cli/* against CLI_DIR. Bare specifiers
        // (node:fs, npm packages) are ignored.
        const resolved = resolveProjectImport(cliDir, file, imp);
        if (!resolved) continue;

        const otherSlice = sliceNameOf(commandsDir, resolved);
        if (
          otherSlice &&
          otherSlice !== slice &&
          !ALLOWED_SHARED.has(otherSlice) &&
          !ALLOWED_EDGES.has(`${slice}->${otherSlice}`)
        ) {
          violations.push(
            `${relative(cliDir, file)} -> commands/${otherSlice}`,
          );
        }
      }
    }
  }

  // Rule 2: Shared layers must never import from commands/.
  for (const layer of SHARED_LAYERS) {
    const layerDir = join(cliDir, layer);
    if (!existsSync(layerDir)) continue;
    const layerFiles = walk(layerDir).filter((file) => !isTestFile(file));
    const layerImports = collectImports(layerFiles);
    for (const file of layerFiles) {
      for (const imp of layerImports.get(file) ?? []) {
        const resolved = resolveProjectImport(cliDir, file, imp);
        if (!resolved) continue;
        const targetSlice = sliceNameOf(commandsDir, resolved);
        if (targetSlice) {
          violations.push(
            `${relative(cliDir, file)} -> commands/${targetSlice} (shared layer must not import commands)`,
          );
        }
      }
    }
  }

  // Rule 5: Standalone hook core must stay dependency-free (node:* or local relative only).
  if (hooksCoreDir && existsSync(hooksCoreDir)) {
    const coreFiles = walk(hooksCoreDir).filter((file) => !isTestFile(file));
    const coreImports = collectImports(coreFiles);
    for (const file of coreFiles) {
      for (const imp of coreImports.get(file) ?? []) {
        if (imp.startsWith("node:")) continue;
        if (imp.startsWith(".")) {
          const resolved = resolve(dirname(file), imp);
          if (isInsideDir(hooksCoreDir, resolved)) continue;
        }
        violations.push(
          `.agents/hooks/core/${basename(file)} -> ${imp} (hook core must remain dependency-free)`,
        );
      }
    }
  }

  return violations;
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  const violations = findBoundaryViolations();
  if (violations.length) {
    console.error("boundary violations detected:");
    for (const violation of violations) console.error(`  ${violation}`);
    process.exit(1);
  }
  console.log("boundaries ok");
}
