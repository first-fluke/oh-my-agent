"""What the install commands brought in, and whether it could contain a task's fix (DESIGN.md Amendment 12).

The install commands bring in tools that depend on the studied packages themselves. A released semver,
picomatch, packaging or humanize that is newer than a task's base may contain the task's fix, in
node_modules or in the virtual environment, where the agent can read it.

`own_copies` finds every installed copy of the task's own package and compares its release date with the
date of the base commit. It reads version numbers and dates only: `name` and `version` of a package.json,
the names of dist-info directories, the vendor.txt of tools that bundle other packages, and the release
dates of the npm registry and PyPI. It never opens a source file of such a copy.

`installed` lists every installed package with its version, so that a run's record shows its dependencies.
"""
from __future__ import annotations

import functools
import json
import re
import urllib.request
from pathlib import Path

from studylib.common import read_json, rel, run
from studylib.tasks import base_date


@functools.lru_cache(maxsize=None)
def release_dates(package: str, language: str) -> dict:
    """{version: first upload, ISO 8601 in UTC} from the package's registry."""
    url = f"https://pypi.org/pypi/{package}/json" if language == "python" else f"https://registry.npmjs.org/{package}"
    with urllib.request.urlopen(url, timeout=120) as response:
        data = json.load(response)
    if language != "python":
        return data["time"]
    return {version: min(f["upload_time_iso_8601"] for f in files) for version, files in data["releases"].items() if files}


def _node_packages(root: Path) -> list[tuple[str, str, str | None]]:
    """(where, name, version) of every package in node_modules."""
    found = []
    for manifest in (root / "node_modules").rglob("package.json"):
        folder = manifest.parent
        if "node_modules" not in (folder.parent.name, folder.parent.parent.name):
            continue  # not the package.json of an installed package
        try:
            data = read_json(manifest)
        except ValueError:
            continue
        if data.get("name"):
            found.append((rel(str(folder.relative_to(root))), data["name"], data.get("version")))
    return found


def _site_packages(root: Path, env: dict) -> Path:
    outcome = run(["python", "-c", "import sysconfig; print(sysconfig.get_path('purelib'))"], root, env=env)
    return Path(outcome["stdout"].strip())


def _python_packages(site: Path) -> list[tuple[str, str, str]]:
    """(where, name, version) of every distribution, except the project itself, installed from its own checkout."""
    found = []
    for info in site.rglob("*.dist-info"):
        name, _, version = info.name.removesuffix(".dist-info").rpartition("-")
        if not (info / "direct_url.json").exists():
            found.append((rel(str(info.parent.relative_to(site))) or ".", name.lower(), version))
    return found


def installed(spec: dict, root: Path, env: dict) -> list[str]:
    """Every installed package as `where name@version`, sorted."""
    packages = _python_packages(_site_packages(root, env)) if spec.get("language") == "python" else _node_packages(root)
    return sorted(f"{where} {name}@{version}" for where, name, version in packages)


def _python_copies(site: Path, package: str) -> list[dict]:
    found = [{"where": where, "version": version} for where, name, version in _python_packages(site) if name == package]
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
    package = spec["package"]
    date = base_date(root, spec["upstream_base"])
    copies = _python_copies(_site_packages(root, env), package) if spec["language"] == "python" else \
        [{"where": where, "version": version} for where, name, version in _node_packages(root) if name == package]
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
