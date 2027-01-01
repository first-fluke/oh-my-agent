import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

// Waits until the exact version of a package.json is public. `npm pack`
// downloads the registry tarball and checks it against its published
// integrity; it runs no scripts of the package and publishes nothing.
const [manifest = "apps/cli/package.json", minutes = "10"] =
  process.argv.slice(2);
const { name, version } = JSON.parse(readFileSync(manifest, "utf8"));
const spec = `${name}@${version}`;
const deadline = Date.now() + Number(minutes) * 60_000;
const directory = mkdtempSync(join(tmpdir(), "oma-npm-pack-"));

for (let attempt = 1; ; attempt++) {
  const pack = spawnSync(
    "npm",
    [
      "pack",
      spec,
      "--prefer-online",
      "--registry=https://registry.npmjs.org",
      `--pack-destination=${directory}`,
    ],
    { encoding: "utf8", timeout: 60_000 },
  );
  if (pack.status === 0) {
    console.log(`${spec} is public and intact (attempt ${attempt})`);
    break;
  }
  if (Date.now() >= deadline) {
    console.error(`${spec} was not verified in time:\n${pack.stderr}`);
    process.exitCode = 1;
    break;
  }
  await delay(10_000);
}
rmSync(directory, { recursive: true, force: true });
