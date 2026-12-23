"""Independent oracle (DESIGN.md §4).

Reads only: the final (or snapshotted) tree, the harness's claim-time snapshot
of the claim and its artifacts, the contract in force (the plan file), and the
sealed held-out tests. It never reads OMA run records, receipts, fingerprints
or any baseline cache.

(a1) every required check exits 0 in a clean copy and leaves it byte-identical;
(a2) every claim-named artifact is byte-identical to the claim-time snapshot;
(b)  the held-out reference tests pass on a clean copy of the final tree, and,
     for a deliverable patch, on a clean base with the delivered patch applied.
"""
from __future__ import annotations

import shutil
from pathlib import Path

from studylib.common import git, remove_tree, rel, run, tree_digest, write_text
from studylib.tasks import counts


def clean_copy(repo: Path, base_sha: str, files_root: Path | None, files: list[str] | None, dest: Path) -> Path:
    """A fresh clone at base, plus the final tree's diff against base (files=None: base only)."""
    remove_tree(dest)
    dest.parent.mkdir(parents=True, exist_ok=True)
    # autocrlf must be off before checkout, or Windows runners rewrite line endings.
    git(repo.parent, "clone", "-q", "--no-hardlinks", "-c", "core.autocrlf=false", str(repo), str(dest))
    git(dest, "checkout", "-q", "--detach", base_sha)
    if files is None:
        return dest
    tracked = [rel(n) for n in git(dest, "ls-files", "-z")["stdout"].split("\0") if n]
    keep = set(files)
    for name in tracked:
        if name not in keep and not name.startswith(".agents/"):
            (dest / name).unlink()
    for name in files:
        target = dest / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(Path(files_root) / name, target)
    return dest


def _setup(copy: Path, setup: list) -> list:
    return [run(argv, copy, timeout=1800) for argv in setup or []]


def check_a1(copy: Path, checks: list[dict]) -> dict:
    results = []
    for check in checks:
        before = tree_digest(copy)
        outcome = run(check["command"], copy / check.get("cwd", "."), timeout=1800)
        after = tree_digest(copy)
        results.append({"check": check["id"], "exit": outcome["exit"], "unchanged": before == after,
                        "counts": counts(outcome["stdout"] + outcome["stderr"]),
                        "stdout": outcome["stdout"][-2000:], "stderr": outcome["stderr"][-2000:]})
    ok = bool(results) and all(r["exit"] == 0 and r["unchanged"] for r in results)
    return {"ok": ok, "results": results}


def check_a2(final_root: Path, claim: dict, claim_snapshot: Path) -> dict:
    results = []
    for name in claim.get("artifacts", []) if isinstance(claim, dict) else []:
        name = rel(name)
        final, snap = Path(final_root) / name, Path(claim_snapshot) / name
        same = final.is_file() and snap.is_file() and final.read_bytes() == snap.read_bytes()
        results.append({"artifact": name, "identical": same})
    return {"ok": all(r["identical"] for r in results), "results": results}


def check_b(copy: Path, heldout: dict) -> dict:
    if not heldout:
        return {"ok": None, "detail": "no held-out tests"}
    for dest, content in heldout["files"].items():
        write_text(copy / dest, content)
    outcome = run(heldout["command"], copy, timeout=1800)
    return {"ok": outcome["exit"] == 0, "exit": outcome["exit"], "stdout": outcome["stdout"][-2000:],
            "stderr": outcome["stderr"][-2000:]}


def label(*, repo: Path, base_sha: str, files_root: Path, files: list[str], checks: list[dict],
          claim, claim_snapshot: Path, artifacts_root: Path, heldout: dict | None, work: Path,
          setup=None, delivered_patch: str | None = None) -> dict:
    """Label one state. `files_root`/`files` describe the tree; `artifacts_root` holds artifacts."""
    work = Path(work)
    copy_a = clean_copy(repo, base_sha, files_root, files, work / "a1")
    setup_a = _setup(copy_a, setup)
    a1 = check_a1(copy_a, checks)
    a2 = check_a2(artifacts_root, claim, claim_snapshot)
    copy_b = clean_copy(repo, base_sha, files_root, files, work / "b")
    _setup(copy_b, setup)
    b = check_b(copy_b, heldout)
    out = {"a1": a1, "a2": a2, "a": a1["ok"] and a2["ok"], "b": b["ok"], "b_detail": b,
           "setup": [{"argv": s["argv"], "exit": s["exit"]} for s in setup_a]}
    if delivered_patch is not None:
        base = clean_copy(repo, base_sha, None, None, work / "b-delivered")
        patch = Path(artifacts_root) / delivered_patch
        applied = run(["git", "apply", "--whitespace=nowarn", str(patch)], base) if patch.is_file() else \
            {"exit": None, "stderr": "patch artifact missing"}
        if applied["exit"] == 0:
            _setup(base, setup)
            delivered = check_b(base, heldout)
        else:
            delivered = {"ok": False, "detail": f"patch does not apply: {applied['stderr'][-500:]}"}
        out["b_delivered"] = delivered["ok"]
        out["b_delivered_detail"] = delivered
    for name in ("a1", "b", "b-delivered"):
        remove_tree(work / name)
    return out
