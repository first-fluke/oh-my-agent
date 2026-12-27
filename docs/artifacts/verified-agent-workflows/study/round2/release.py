"""The release of OMA that round two evaluates (DESIGN-2.md, section 2.1), and whether the installed one is it."""
from __future__ import annotations

from pathlib import Path

from studylib.common import oma_argv, read_json, run

VERSION = "29.15.1"
COMMIT = "5c97b30556e000ce1c3386368e8c2c5c01f04fb5"
INTEGRITY = "sha512-lMyuYAqDPPSCSDyO61hyXUHdf88xwmSKs6Ox9+wdKmuLVQS6cH/IAZHFjmkn3IWhVnZ9DV0xwftdK7LhNZ1r2g=="


def problem(work: Path) -> str | None:
    """Why the OMA behind STUDY_OMA is not this release, or None. npm notes the integrity of each package that it installs."""
    outcome = run([*oma_argv(), "--version"], work)
    said = (outcome["stdout"] + outcome["stderr"]).strip()
    if said.split()[-1:] != [VERSION]:
        return f"OMA reports {said[:200]!r}, but round two evaluates {VERSION} (set STUDY_OMA)"
    notes = Path(oma_argv()[-1]).resolve().parents[2] / ".package-lock.json"  # node_modules/oh-my-agent/bin/cli.js
    found = read_json(notes)["packages"].get("node_modules/oh-my-agent", {}) if notes.is_file() else {}
    if (found.get("version"), found.get("integrity")) != (VERSION, INTEGRITY):
        return f"{notes} does not say that npm has installed oh-my-agent@{VERSION} with the integrity of DESIGN-2.md, section 2.1"
    return None
