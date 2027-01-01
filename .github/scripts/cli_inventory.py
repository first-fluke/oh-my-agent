"""Check the same CLI file list before publication and in the registry tarball."""

import json
from pathlib import Path, PurePosixPath
import subprocess


def check_inventory(names):
    for name in names:
        if "benchmarks" in PurePosixPath(name).parts or name.endswith(".bench.ts"):
            raise ValueError(f"Benchmark in distribution: {ascii(name)}")


def check_cli(manifest, names):
    check_inventory(names)
    required = {"bin/cli.js", "bin/oma-code.js", "bin/cli-main.js", "bin/cli-hook.js"}
    required.update(path.removeprefix("./") for path in manifest["bin"].values())
    missing = required.difference(names)
    if missing:
        raise ValueError(f"Missing CLI files: {ascii(sorted(missing))}")


if __name__ == "__main__":
    cli = Path(__file__).resolve().parents[2] / "apps" / "cli"
    manifest = json.loads((cli / "package.json").read_text(encoding="utf-8"))
    result = subprocess.run(
        ["npm", "pack", "--dry-run", "--ignore-scripts", "--json"],
        cwd=cli, capture_output=True, check=True, timeout=60,
    )
    [package] = json.loads(result.stdout)
    names = sorted(entry["path"] for entry in package["files"])
    check_cli(manifest, names)
    print(f"Packed CLI files ({len(names)}): {json.dumps(names)}")
