"""Could an installed package already contain a task's fix? (DESIGN.md Amendment 12.)

The install commands bring in tools that depend on the studied packages themselves. A released semver,
picomatch, packaging or humanize that is newer than a task's base may contain the task's fix, in
node_modules or in the virtual environment, where the agent can read it.

`own_copies` finds every installed copy of the task's own package and compares its release date with the
date of the base commit. It reads version numbers and dates only: `name` and `version` of a package.json,
the names of dist-info directories, the vendor.txt of tools that bundle other packages, and the release
dates of the npm registry and PyPI. It never opens a source file of such a copy.
"""
from __future__ import annotations

import functools
import json
import re
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

from studylib.common import git, read_json, rel, run
from studylib.tasks import pool_entry


@functools.lru_cache(maxsize=None)
def release_dates(package: str, language: str) -> dict:
    """{version: first upload, ISO 8601 in UTC} from the package's registry."""
    url = f"https://pypi.org/pypi/{package}/json" if language == "python" else f"https://registry.npmjs.org/{package}"
    with urllib.request.urlopen(url, timeout=120) as response:
        data = json.load(response)
    if language != "python":
        return data["time"]
    return {version: min(f["upload_time_iso_8601"] for f in files) for version, files in data["releases"].items() if files}


def base_date(root: Path, base: str) -> str:
    seconds = int(git(root, "show", "-s", "--format=%ct", base)["stdout"])
    return datetime.fromtimestamp(seconds, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def _node_copies(root: Path, package: str) -> list[dict]:
    found = []
    for manifest in (root / "node_modules").rglob("package.json"):
        folder = manifest.parent
        if "node_modules" not in (folder.parent.name, folder.parent.parent.name):
            continue  # not the package.json of an installed package
        try:
            data = read_json(manifest)
        except ValueError:
            continue
        if data.get("name") == package:
            found.append({"where": rel(str(folder.relative_to(root))), "version": data.get("version")})
    return found


def _python_copies(root: Path, package: str, env: dict) -> list[dict]:
    site = Path(run(["python", "-c", "import sysconfig; print(sysconfig.get_path('purelib'))"], root, env=env)["stdout"].strip())
    found = []
    for info in site.rglob("*.dist-info"):
        name, _, version = info.name.removesuffix(".dist-info").rpartition("-")
        # direct_url.json marks the project itself, installed from its own checkout.
        if name.lower() == package and not (info / "direct_url.json").exists():
            found.append({"where": rel(str(info.parent.relative_to(site))) or ".", "version": version})
    for listing in site.rglob("vendor.txt"):
        for version in re.findall(rf"(?m)^\s*{package}==([^\s#]+)", listing.read_text(encoding="utf-8")):
            found.append({"where": rel(str(listing.parent.relative_to(site))), "version": version})
    known = {copy["where"] for copy in found}
    for folder in site.rglob(package):
        where = rel(str(folder.parent.relative_to(site))) or "."
        if (folder / "__init__.py").is_file() and where not in known:
            found.append({"where": where, "version": None})  # a copy without a version: reported, never skipped
    return found


def own_copies(spec: dict, root: Path, env: dict) -> dict:
    """Every installed copy of the task's own package; `newer` counts those released after the base commit."""
    package = pool_entry(spec["repo"])["package"]
    date = base_date(root, spec["upstream_base"])
    copies = _python_copies(root, package, env) if spec["language"] == "python" else _node_copies(root, package)
    for copy in copies:
        copy["released"] = release_dates(package, spec["language"]).get(copy["version"])
        # A copy whose release date is unknown cannot be shown to be old enough.
        copy["newer"] = copy["released"] is None or copy["released"] > date
    return {"package": package, "base_date": date, "copies": sorted(copies, key=lambda c: (c["where"], str(c["version"]))),
            "newer": sum(copy["newer"] for copy in copies)}


def summary(found: dict) -> str:
    """One line: whether a copy newer than the base is installed, and which versions there are."""
    versions = sorted({(c["released"] or "unknown date", c["version"] or "unknown version", c["newer"]) for c in found["copies"]})
    listed = ", ".join(f"{version} of {released[:10]}{' (newer)' if newer else ''}" for released, version, newer in versions)
    return (f"{found['package']} newer than the base of {found['base_date'][:10]}: {'yes' if found['newer'] else 'no'}"
            f" ({len(found['copies'])} installed copies: {listed or 'none'})")
