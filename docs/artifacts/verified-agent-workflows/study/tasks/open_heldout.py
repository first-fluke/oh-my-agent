#!/usr/bin/env python3
"""The held-out files of S2, S6 and S9, for the one session that repairs these contracts (DESIGN.md Amendment 23).

For each of the three tasks, this script takes the held-out files from the sealed fix commit and runs them on the task's
trial fix, as oracle (b) does. It packs

- `heldout/`: these files, and nothing else of the fix;
- `output.txt`: what the run prints;
- if the run fails where the repository keeps recorded output, `rewritten/`: that output as the test runner writes it for
  the trial fix, and `output-rewritten.txt`: what this second run prints.

This repository is public, and so are the artifacts of its CI. So the pack leaves the job only in encrypted form, for the
certificate in STUDY_OPEN_FOR (base64 of its DER form). The session makes the key for this one time and deletes it later.

The manual CI job `open-heldout` gives this script the sealed manifest, which nobody opens. The script refuses every other
task, and it prints fixed words only. `--rehearse` reads no manifest and no fix: known tests stand in for upstream's, as in
trial_fixes.py.
"""
from __future__ import annotations

import os
import sys
import textwrap
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from oracle import oracle  # noqa: E402
from studylib.common import discard, run, write_text  # noqa: E402
from tasks.contracts_on_fixes import command_line, copy_with, study_base  # noqa: E402
from tasks.select.heldout_files import result_line, step, write_changes  # noqa: E402
from tasks.trial_fixes import TRIAL, apply_fix, known_tests, upstream_tests  # noqa: E402

OPENED = ("S2", "S6", "S9")


def recorded_output(copy: Path, pool: dict) -> dict:
    files = (path for name in pool["expected_output"] for path in (copy / name).rglob("*") if path.is_file())
    return {path.relative_to(copy).as_posix(): path.read_bytes() for path in files}


def pack_task(spec: dict, pool: dict, patch: Path, sealed: dict | None, work: Path) -> dict:
    """{name in the pack: its bytes} for one task."""
    heldout = None if sealed is None else upstream_tests(spec, pool, sealed, work / "fix")
    project = work / "project"
    base = step("preparing the base", study_base, spec, project)
    if sealed is None:
        heldout = known_tests(spec, pool, project)
    environment = step("installing", oracle.prepare, project, base, spec, work / "oracle-env")
    copy = step("making the clean copy", copy_with, {}, spec, project, base, environment, work / "copy")
    step("applying the trial fix", apply_fix, patch, copy)
    step("writing the held-out files", write_changes, copy, heldout["files"])
    packed = {f"heldout/{name}": data for name, data in heldout["files"].items()}

    def run_tests(output: str, **variables: str) -> bool:
        outcome = step("running the held-out tests", run, heldout["command"], copy, {**environment["env"], **variables}, 1800)
        packed[output] = f"exit status {outcome['exit']}\n{outcome['stdout']}\n{outcome['stderr']}".encode()
        return outcome["exit"] == 0

    if not run_tests("output.txt") and heldout["regenerate"]:
        before = recorded_output(copy, pool)
        run_tests("output-rewritten.txt", **heldout["regenerate"])
        packed.update({f"rewritten/{name}": data for name, data in recorded_output(copy, pool).items() if before.get(name) != data})
    return packed


def pack_tasks(tasks: list[tuple[dict, dict]], sealed: dict | None, work: Path, trial: Path = TRIAL) -> dict | None:
    """The pack of all chosen tasks, or None if a step failed. Prints one line for each task, without any message of an error."""
    packed, failed = {}, 0
    for spec, pool in tasks:
        task = spec["id"]

        def pack() -> tuple[bool, str]:
            files = pack_task(spec, pool, trial / f"{task}.patch", sealed[task] if sealed is not None else None, work / task)
            packed.update({f"{task}/{name}": data for name, data in files.items()})
            return True, "packed"

        ok, line = result_line(task, pack)
        print(line, flush=True)
        failed += not ok
        discard(work / task)
    return None if failed else packed


def encrypt(packed: dict, certificate: str, out: Path) -> None:
    """Write the pack to `out` as a ZIP file that only the key of the certificate opens (CMS with AES-256)."""
    plain, recipient = out.with_suffix(".zip"), out.with_suffix(".pem")
    with zipfile.ZipFile(plain, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data in packed.items():
            archive.writestr(name, data)
    write_text(recipient, f"-----BEGIN CERTIFICATE-----\n{textwrap.fill(certificate, 64)}\n-----END CERTIFICATE-----\n")
    outcome = run(["openssl", "cms", "-encrypt", "-binary", "-aes256", "-in", str(plain), "-outform", "DER", "-out", str(out), str(recipient)],
                  out.parent)
    plain.unlink()
    if outcome["exit"] != 0:
        out.unlink(missing_ok=True)
        raise SystemExit("the pack was not encrypted, so nothing is left of it")


def main() -> int:
    tasks, sealed, work = command_line(__doc__, among=OPENED)
    packed = pack_tasks(tasks, sealed, work)
    if packed is None:
        return 1
    encrypt(packed, os.environ["STUDY_OPEN_FOR"], work / "heldout.cms")
    print(f"{len(tasks)} tasks packed and encrypted")
    return 0


if __name__ == "__main__":
    sys.exit(main())
