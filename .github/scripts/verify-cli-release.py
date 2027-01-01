"""Read public release artifacts and smoke-test disposable installs on CI runners."""

import base64
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tarfile
import urllib.request

VERSION = os.environ["OMA_RELEASE_VERSION"]
if not re.fullmatch(r"\d+\.\d+\.\d+", VERSION):
    raise ValueError("Expected an exact stable version")
FIX_COMMIT = os.environ.get("OMA_FIX_COMMIT", "")
if FIX_COMMIT and not re.fullmatch(r"[a-f0-9]{40}", FIX_COMMIT):
    raise ValueError("Expected a full fix commit SHA")
INSTALLER_COMMIT = os.environ.get("OMA_INSTALLER_COMMIT", "")
if INSTALLER_COMMIT and not re.fullmatch(r"[a-f0-9]{40}", INSTALLER_COMMIT):
    raise ValueError("Expected a full installer commit SHA")
ROOT = Path(os.environ["RUNNER_TEMP"]) / "oma-release-verification"
ROOT.mkdir()
REPO = "https://api.github.com/repos/first-fluke/oh-my-agent"
TAG = f"cli-v{VERSION}"
WINDOWS = os.name == "nt"


def read(url):
    headers = {"User-Agent": "oma-release-verification"}
    if url.startswith("https://api.github.com/") and os.environ.get("GH_TOKEN"):
        headers["Authorization"] = "Bearer " + os.environ["GH_TOKEN"]
    request = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def metadata(url):
    return json.loads(read(url))


def check_inventory(names):
    for member in names:
        assert "benchmarks" not in Path(member).parts and not member.endswith(".bench.ts"), member


def run(command, env, log, timeout=300):
    result = subprocess.run(command, env=env, cwd=ROOT, capture_output=True,
                            text=True, encoding="utf-8", errors="replace", timeout=timeout,
                            shell=WINDOWS and str(command[0]).lower().endswith((".cmd", ".bat")))
    (ROOT / log).write_text(result.stdout + result.stderr, encoding="utf-8")
    if result.returncode:
        raise RuntimeError(f"{log}: exit {result.returncode}: {result.stdout}\n{result.stderr}")
    return result.stdout.strip()


release = metadata(f"{REPO}/releases/tags/{TAG}")
if FIX_COMMIT:
    comparison = metadata(f"{REPO}/compare/{FIX_COMMIT}...{TAG}")
    assert comparison["status"] in ("ahead", "identical"), comparison["status"]
expected = set()
archives = ("agent-skills.tar.gz", "oma-agent-plugin.tar.gz", "oma-antigravity-plugin.tar.gz")
for name in archives:
    expected.update((name, name + ".sha256"))
assert {asset["name"] for asset in release["assets"]} == expected
inventory = []
for asset in release["assets"]:
    data = read(asset["browser_download_url"])
    assert len(data) == asset["size"]
    digest = hashlib.sha256(data).hexdigest()
    if asset.get("digest"):
        assert asset["digest"] == f"sha256:{digest}"
    (ROOT / asset["name"]).write_bytes(data)
    inventory.append({"name": asset["name"], "bytes": len(data), "sha256": digest})
for name in archives:
    checksum, filename = (ROOT / (name + ".sha256")).read_text().split()
    assert filename == name
    assert checksum == hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
    with tarfile.open(ROOT / name) as archive:
        names = archive.getnames()
        check_inventory(names)
        assert names and all(not Path(member).is_absolute() and ".." not in Path(member).parts for member in names)
package = metadata(f"https://registry.npmjs.org/oh-my-agent/{VERSION}")
tags = metadata("https://registry.npmjs.org/-/package/oh-my-agent/dist-tags")
assert package["name"] == "oh-my-agent" and package["version"] == VERSION
if os.environ.get("OMA_REQUIRE_LATEST") == "true":
    assert tags["latest"] == VERSION, tags
tarball = read(package["dist"]["tarball"])
integrity = "sha512-" + base64.b64encode(hashlib.sha512(tarball).digest()).decode()
assert package["dist"]["integrity"] == integrity
assert package["dist"]["shasum"] == hashlib.sha1(tarball).hexdigest()
(ROOT / "npm-package.tgz").write_bytes(tarball)
with tarfile.open(ROOT / "npm-package.tgz") as archive:
    packed = json.load(archive.extractfile("package/package.json"))
    assert packed["name"] == "oh-my-agent" and packed["version"] == VERSION
    commands = {"package/" + path.removeprefix("./") for path in packed["bin"].values()}
    bundles = {"package/bin/cli-main.js", "package/bin/cli-hook.js"}
    names = archive.getnames()
    check_inventory(names)
    assert (commands | bundles).issubset(names)

# Use no developer credentials; keep all install state inside runner scratch.
env = {key: value for key, value in os.environ.items()
       if not any(part in key.upper() for part in ("TOKEN", "SECRET", "PASSWORD", "NPM_CONFIG", "NODE_AUTH"))}
env.update({"CI": "1", "NO_COLOR": "1", "OMA_SKIP_VERSION_CHECK": "1"})
prefix = ROOT / "npm-prefix"
userconfig = ROOT / "empty.npmrc"
globalconfig = ROOT / "empty-global.npmrc"
userconfig.touch()
globalconfig.touch()
npm = shutil.which("npm.cmd" if WINDOWS else "npm")
assert npm
run([npm, "install", "--global", "--prefix", str(prefix), "--cache", str(ROOT / "npm-cache"),
     "--userconfig", str(userconfig), "--globalconfig", str(globalconfig),
     "--registry", "https://registry.npmjs.org", "--ignore-scripts", "--no-audit", "--no-fund",
     f"oh-my-agent@{VERSION}"], env, "npm-install.log")
launcher = prefix / ("oma.cmd" if WINDOWS else "bin/oma")
npm_version = run([str(launcher), "--version"], env, "npm-version.log", 30)
assert npm_version == VERSION, npm_version

assert shutil.which("oma", path=env["PATH"]) is None, "Runner already has oma on PATH"
home = ROOT / "bootstrap-home"
home.mkdir()
env.update({"HOME": str(home), "USERPROFILE": str(home), "XDG_CACHE_HOME": str(home / ".cache"),
            "BUN_INSTALL": str(home / ".bun"), "BUN_INSTALL_GLOBAL_DIR": str(home / ".bun/install/global"),
            "BUN_INSTALL_BIN": str(home / ".bun/bin"), "BUN_INSTALL_CACHE_DIR": str(home / ".bun/cache"),
            "UV_CACHE_DIR": str(home / ".cache/uv"), "UV_TOOL_DIR": str(home / ".local/share/uv/tools"),
            "UV_TOOL_BIN_DIR": str(home / ".local/bin"),
            "OMA_INSTALL_NO_RUN": "1", "OMA_CLI_PACKAGE": f"oh-my-agent@{VERSION}"})
if WINDOWS:
    env.update({"npm_config_prefix": str(home / ".local/npm"),
                "npm_config_cache": str(home / ".cache/npm"),
                "npm_config_userconfig": str(userconfig),
                "npm_config_globalconfig": str(globalconfig)})
installer = "install.ps1" if WINDOWS else "install.sh"
script = ROOT / installer
installer_ref = INSTALLER_COMMIT or TAG
script.write_bytes(read(f"https://raw.githubusercontent.com/first-fluke/oh-my-agent/{installer_ref}/apps/cli/{installer}"))
command = ["pwsh", "-NoProfile", "-File", str(script)] if WINDOWS else ["bash", str(script)]
output = run(command, env, "bootstrap.log", 600)
assert "oma installed" in output, output
bootstrap_launcher = home / ".local/npm/oma.cmd" if WINDOWS else home / ".bun/bin/oma"
bootstrap_version = run([str(bootstrap_launcher), "--version"], env, "bootstrap-version.log", 30)
assert bootstrap_version == VERSION, bootstrap_version
receipt = {"version": VERSION, "tag": TAG, "fix_commit": FIX_COMMIT,
           "platform": platform.platform(), "architecture": platform.machine(),
           "release_url": release["html_url"], "inventory": inventory,
           "npm": {"latest": tags["latest"], "integrity": integrity,
                   "tarball_bytes": len(tarball), "launcher": str(launcher),
                   "reported_version": npm_version, "lifecycle_scripts": "disabled"},
           "bootstrap": {"source_ref": installer_ref, "installer": installer, "reported_version": bootstrap_version,
                                "launcher": str(bootstrap_launcher)}}
(ROOT / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
print(json.dumps(receipt, indent=2))
