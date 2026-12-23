"""Reconcile OMA's adapter with the interpreter that owns the Serena executable."""

import argparse
import hashlib
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import tempfile

# The adapter client calls Serena's REPL, which requires v2.
MIN_VERSION = (2, 0, 0)
MAX_MAJOR = 2

# The appended block is delimited so a later reconcile can replace it instead of
# appending a second copy, and so a human can see what OMA added.
BLOCK_START = "# >>> oma adapter (managed by oma; safe to remove) >>>"
BLOCK_END = "# <<< oma adapter <<<"
# Installs patched before the guard appended these lines directly. They must be
# replaced, never duplicated, when such an installation is reconciled again.
LEGACY_LINES = frozenset(
    {
        "from .oma_dart import GetDartProjectDiagnosticsTool",
        "from .oma_symbol_cache import install_symbol_cache as _install_symbol_cache",
        "_install_symbol_cache()",
    }
)
MODULES = (
    "oma_dart.py",
    "oma_symbol_cache.py",
    "oma_lifecycle.py",
    "oma_python.py",
    "oma_worktrees.py",
    "oma_outside.py",
)
# Written by the guarded block at import time; read back here for doctor/check.
STATUS_FILE = "tools/oma_adapter_status.json"

BLOCK_BODY = '''
def _oma_record_adapter(part, error):
    """Record one adapter part beside this package; recording never raises."""
    try:
        import json as _oma_json
        from pathlib import Path as _oma_Path

        path = _oma_Path(__file__).with_name("oma_adapter_status.json")
        try:
            status = _oma_json.loads(path.read_text())
        except Exception:
            status = {}
        if not isinstance(status, dict):
            status = {}
        parts = status.get("parts")
        if not isinstance(parts, dict):
            parts = {}
        parts[part] = (
            {"status": "enabled"}
            if error is None
            else {
                "status": "disabled",
                "reason": f"{type(error).__name__}: {error}",
            }
        )
        status["parts"] = parts
        path.write_text(_oma_json.dumps(status))
    except Exception:
        pass


# An upstream rename must only disable OMA's adapter, never `import serena.tools`.
try:
    from . import oma_dart as _oma_dart

    _oma_dart.install_dart_adapter()
except Exception as _oma_error:
    _oma_record_adapter("dart", _oma_error)
else:
    GetDartProjectDiagnosticsTool = _oma_dart.GetDartProjectDiagnosticsTool
    _oma_record_adapter("dart", None)

try:
    from .oma_symbol_cache import install_symbol_cache as _oma_install_symbol_cache

    _oma_install_symbol_cache()
except Exception as _oma_error:
    _oma_record_adapter("symbol-cache", _oma_error)
else:
    _oma_record_adapter("symbol-cache", None)

try:
    from .oma_lifecycle import install_lifecycle as _oma_install_lifecycle

    _oma_install_lifecycle()
except Exception as _oma_error:
    _oma_record_adapter("lifecycle", _oma_error)
else:
    _oma_record_adapter("lifecycle", None)

try:
    from .oma_python import install_python as _oma_install_python

    _oma_install_python()
except Exception as _oma_error:
    _oma_record_adapter("python", _oma_error)
else:
    _oma_record_adapter("python", None)

try:
    from .oma_worktrees import install_worktrees as _oma_install_worktrees

    _oma_install_worktrees()
except Exception as _oma_error:
    _oma_record_adapter("worktrees", _oma_error)
else:
    _oma_record_adapter("worktrees", None)

try:
    from .oma_outside import install_outside as _oma_install_outside

    _oma_install_outside()
except Exception as _oma_error:
    _oma_record_adapter("outside-places", _oma_error)
else:
    _oma_record_adapter("outside-places", None)
'''

BLOCK = f"{BLOCK_START}\n{BLOCK_BODY.strip()}\n{BLOCK_END}\n"


def version_tuple(version):
    match = re.match(r"(\d+(?:\.\d+)*)", version)
    if not match:
        return None
    parts = [int(part) for part in match.group(1).split(".")]
    return tuple(parts + [0] * (3 - len(parts)))


def is_supported(version):
    parsed = version_tuple(version)
    return (
        parsed is not None
        and parsed >= MIN_VERSION
        and parsed[0] <= MAX_MAJOR
    )


def atomic_write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(dir=path.parent, prefix=".oma-")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as output:
            output.write(content)
        if path.exists():
            os.chmod(temporary, path.stat().st_mode & 0o777)
        os.replace(temporary, path)
    finally:
        Path(temporary).unlink(missing_ok=True)


def strip_adapter(text):
    """Remove every OMA block and legacy unguarded line, keeping upstream text."""
    without_blocks = re.sub(
        re.escape(BLOCK_START) + r".*?" + re.escape(BLOCK_END) + r"\n?",
        "",
        text,
        flags=re.DOTALL,
    )
    return "".join(
        line
        for line in without_blocks.splitlines(keepends=True)
        if line.strip() not in LEGACY_LINES
    )


def patched(text):
    """Upstream text plus exactly one guarded block."""
    base = strip_adapter(text).rstrip("\n")
    return f"{base}\n\n{BLOCK}" if base else BLOCK


def read_disabled(package):
    """Adapter parts the last Serena start recorded as disabled, with reasons."""
    try:
        status = json.loads((package / STATUS_FILE).read_text())
    except (OSError, ValueError):
        return []
    parts = status.get("parts") if isinstance(status, dict) else None
    if not isinstance(parts, dict):
        return []
    return [
        {"part": part, "reason": str(entry.get("reason", "unknown"))}
        for part, entry in sorted(parts.items())
        if isinstance(entry, dict) and entry.get("status") == "disabled"
    ]


def reconcile(package, version, source, check_only=False, sdk_version=""):
    if not is_supported(version):
        return {
            "status": "unsupported",
            "version": version,
            "error": f"Serena {version} is not supported by this OMA adapter "
                     f"(supported: >={'.'.join(map(str, MIN_VERSION))}, "
                     f"<{MAX_MAJOR + 1}.0.0)",
        }
    payloads = {
        package / "tools" / name: (source / name).read_text("utf-8") for name in MODULES
    }
    init = package / "tools/__init__.py"
    text = init.read_text("utf-8")
    updated = patched(text)
    outdated = [
        target
        for target, payload in payloads.items()
        if not target.is_file() or target.read_text("utf-8") != payload
    ]
    changed = updated != text or bool(outdated)
    if not check_only:
        for target in outdated:
            atomic_write(target, payloads[target])
        if updated != text:
            atomic_write(init, updated)
    revision = hashlib.sha256(
        "".join([version, sdk_version, *payloads.values(), BLOCK]).encode()
    ).hexdigest()
    result = {
        "status": "missing" if check_only and changed else "ready",
        "version": version,
        "changed": changed and not check_only,
        "revision": revision,
        "package": str(package),
    }
    disabled = read_disabled(package)
    if disabled:
        result["disabled"] = disabled
        result["degraded"] = "; ".join(
            f"OMA {entry['part']} adapter disabled: {entry['reason']}"
            for entry in disabled
        )
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        version = importlib.metadata.version("serena-agent")
        package = Path(importlib.util.find_spec("serena").origin).parent
        # Serena's dependencies can be upgraded without a new Serena version, and
        # the MCP SDK decides part of its answers.
        sdk_version = importlib.metadata.version("mcp")
        result = reconcile(
            package, version, Path(__file__).parent, args.check, sdk_version
        )
    except Exception as error:
        result = {"status": "error", "error": str(error)}
    print(json.dumps(result))


if __name__ == "__main__":
    main()
