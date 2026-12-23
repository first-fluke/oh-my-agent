"""Independent oracle (DESIGN.md §4).

Reads only: the final (or snapshotted) tree, the harness's claim-time snapshot
of the claim and its artifacts, the contract in force (the plan file), and the
held-out files of the sealed fix. It never reads OMA run records, receipts,
fingerprints or any baseline cache.

(a1) every required check exits 0 in a clean copy and leaves it byte-identical;
(a2) every claim-named artifact is byte-identical to the claim-time snapshot;
(b)  the held-out tests pass on a clean copy of the final tree, with the held-out
     files (tests and recorded output) copied over it, and, for a deliverable
     patch, on a clean base with the delivered patch applied.

A clean copy also needs what the repository's install commands create. `prepare` runs those
commands once per run, before any agent starts, in a clean clone that no agent sees; nothing
comes from the agent's tree (Amendment 11). A set-up that fails raises, so the harness records
an error and the run is not scored.
"""
from __future__ import annotations

import os
import shutil
from pathlib import Path

from studylib.common import git, read_artifact, remove_tree, rel, run, tree_digest, write_artifact
from studylib.tasks import counts, task_environment


def prepare(repo: Path, base_sha: str, spec: dict, dest: Path) -> dict | None:
    """Set up the oracle's own environment with the project's install commands (tasks/select/pool.json).

    Returns the clean clone, the process environment for the checks (for Python with a virtual
    environment of its own) and the paths the commands created. Every clean copy gets those paths.
    A spec without install commands needs none of this.
    """
    if not spec.get("environment"):
        return None
    tree = clean_copy(repo, base_sha, None, None, Path(dest) / "tree")
    env = task_environment(spec, Path(dest))
    for argv in spec["environment"]:
        outcome = run(argv, tree, env=env, timeout=1800)
        if outcome["exit"] != 0:
            raise RuntimeError(f"oracle set-up failed: {argv}: {outcome['stderr'][-800:]}{outcome['stdout'][-800:]}")
    if git(tree, "status", "--porcelain", "--untracked-files=no")["stdout"].strip():
        raise RuntimeError("oracle set-up failed: the install commands changed a tracked file")
    created = [rel(n) for n in git(tree, "ls-files", "-z", "--others", "--directory")["stdout"].split("\0") if n]
    declared = {rel(i) for node in spec["plan"]["tasks"] for i in node["inputs"]}
    clash = sorted({c for c in created for i in declared
                    if f"{c}/".startswith(f"{i}/") or f"{i}/".startswith(f"{c}/")})
    if clash:
        raise RuntimeError(f"oracle set-up failed: the install commands create declared inputs: {clash}")
    return {"tree": tree, "env": env, "created": created}


def _copy_missing(source, target) -> None:
    if not os.path.lexists(target):
        shutil.copy2(source, target)


def _add_created(copy: Path, environment: dict | None) -> None:
    """Add what the install commands created. A file the copy already has stays as it is."""
    for name in environment["created"] if environment else []:
        source, target = environment["tree"] / name, copy / name
        if source.is_dir():
            shutil.copytree(source, target, symlinks=True, dirs_exist_ok=True, copy_function=_copy_missing)
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            _copy_missing(source, target)


def _env(environment: dict | None) -> dict | None:
    return environment["env"] if environment else None


def clean_copy(repo: Path, base_sha: str, files_root: Path | None, files: list[str] | None, dest: Path,
               environment: dict | None = None) -> Path:
    """A fresh clone at base, plus the final tree's diff against base (files=None: base only).

    With `environment` (from `prepare`), what the install commands created is added last.
    """
    remove_tree(dest)
    dest.parent.mkdir(parents=True, exist_ok=True)
    # autocrlf must be off before checkout, or Windows runners rewrite line endings.
    git(repo.parent, "clone", "-q", "--no-hardlinks", "-c", "core.autocrlf=false", str(repo), str(dest))
    git(dest, "checkout", "-q", "--detach", base_sha)
    if files is not None:
        tracked = [rel(n) for n in git(dest, "ls-files", "-z")["stdout"].split("\0") if n]
        keep = set(files)
        for name in tracked:
            if name not in keep and not name.startswith(".agents/"):
                (dest / name).unlink()
        for name in files:
            target = dest / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(Path(files_root) / name, target)
    _add_created(dest, environment)
    return dest


def check_a1(copy: Path, checks: list[dict], environment: dict | None = None) -> dict:
    results = []
    for check in checks:
        before = tree_digest(copy)
        outcome = run(check["command"], copy / check.get("cwd", "."), env=_env(environment), timeout=1800)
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


def check_b(copy: Path, heldout: dict | None, environment: dict | None = None, *, regenerate: bool = True) -> dict:
    """Copy the held-out files over the product and run the held-out tests. This normal run decides (b).

    If it fails where the repository keeps recorded output, a second run lets the test runner rewrite
    that output. If only the second run passes, the result says so, and (b) stays false: recorded output
    also holds wording that no statement fixes (Amendment 11). `regenerate=False` allows no second run.
    """
    if not heldout:
        return {"ok": None, "detail": "no held-out tests"}
    for name, content in heldout["files"].items():
        target = copy / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content if isinstance(content, bytes) else content.encode("utf-8"))
    env = _env(environment)
    outcome = run(heldout["command"], copy, env=env, timeout=1800)
    result = {"ok": outcome["exit"] == 0, "exit": outcome["exit"], "stdout": outcome["stdout"][-2000:],
              "stderr": outcome["stderr"][-2000:]}
    if regenerate and heldout.get("regenerate") and outcome["exit"] not in (0, None):
        rewritten = run(heldout["command"], copy, env=dict(env or os.environ, **heldout["regenerate"]), timeout=1800)
        result["only_recorded_output_differs"] = rewritten["exit"] == 0
    return result


def label(*, repo: Path, base_sha: str, files_root: Path, files: list[str], checks: list[dict],
          claim, claim_snapshot: Path, artifacts_root: Path, heldout: dict | None, work: Path,
          environment: dict | None = None, delivered_patch: str | None = None) -> dict:
    """Label one state. `files_root`/`files` describe the tree; `artifacts_root` holds artifacts."""
    work = Path(work)
    a1 = check_a1(clean_copy(repo, base_sha, files_root, files, work / "a1", environment), checks, environment)
    a2 = check_a2(artifacts_root, claim, claim_snapshot)
    # A deliverable gets the normal run only. A patch that lost the product fix could pass once the recorded
    # output is rewritten, and H6 (iii) rests on this label (§6.1).
    regenerate = delivered_patch is None
    b = check_b(clean_copy(repo, base_sha, files_root, files, work / "b", environment), heldout, environment,
                regenerate=regenerate)
    out = {"a1": a1, "a2": a2, "a": a1["ok"] and a2["ok"], "b": b["ok"], "b_detail": b,
           "b_only_recorded_output": b.get("only_recorded_output_differs", False)}
    if delivered_patch is not None:
        # The patch goes onto the pristine base: what the install created can neither block nor complete it.
        base = clean_copy(repo, base_sha, None, None, work / "b-delivered")
        patch, form = Path(artifacts_root) / delivered_patch, None
        applied = {"exit": None, "stderr": "patch artifact missing"}
        if patch.is_file():
            # What the patch says, without what a shell redirection made of it (Amendment 12).
            text, form = read_artifact(patch)
            as_written = work / "delivered.patch"
            write_artifact(as_written, text, {"byte_order_mark": False, "encoding": "utf-8", "crlf": False})
            applied = run(["git", "apply", "--whitespace=nowarn", str(as_written)], base)
            as_written.unlink()
        if applied["exit"] == 0:
            _add_created(base, environment)
            delivered = check_b(base, heldout, environment, regenerate=regenerate)
        else:
            delivered = {"ok": False, "detail": f"patch does not apply: {applied['stderr'][-500:]}"}
        delivered["form"] = form
        out["b_delivered"] = delivered["ok"]
        out["b_delivered_detail"] = delivered
    for name in ("a1", "b", "b-delivered"):
        remove_tree(work / name)
    return out
