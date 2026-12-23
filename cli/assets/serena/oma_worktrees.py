"""Leave the Git worktrees inside a project out of it (Serena 2.x).

Installed as serena.tools.oma_worktrees. Orca and others put the worktrees of a
repository inside its main checkout. Serena would index every copy, and a
search would return all of them.

Only a worktree with a .serena/project.yml is left out. A session in one without
that file is served by the project around it, which then has to see the files.

The worktrees come from the files behind `git worktree list`, so the project's
configuration names no path of this machine and a new worktree counts at once.
"""

import re
from functools import lru_cache
from pathlib import Path, PurePath

from serena.project import Project
from solidlsp import SolidLanguageServer
from solidlsp.language_servers.ty_server import TyLanguageServer

# Upstream members the patches replace.
REQUIRED_MEMBERS = {
    Project: ("_is_ignored_relative_path",),
    SolidLanguageServer: ("is_ignored_path",),
    TyLanguageServer: ("_create_base_initialize_params",),
}

_listed = {}
_installed = False


@lru_cache
def worktrees_folder(root):
    """Where Git lists the linked worktrees of the repository around `root`."""
    for folder in [Path(root), *Path(root).parents]:
        git = folder / ".git"
        if git.is_file():  # `root` is itself a linked worktree or a submodule
            git = folder / git.read_text("utf-8").removeprefix("gitdir:").strip()
            common = git / "commondir"
            if common.is_file():
                git = git / common.read_text("utf-8").strip()
        if git.is_dir():
            return git / "worktrees"
    return None


def worktrees_below(root):
    """Paths of the linked worktrees below `root`, relative to it."""
    try:
        folder = worktrees_folder(root)
        # Adding or removing a worktree changes the folder.
        key = (root, folder.stat().st_mtime_ns)
        if _listed.get(folder, (None,))[0] == key:
            return _listed[folder][1]
        entries = list(folder.iterdir())
    except (AttributeError, OSError, ValueError):
        return []
    top, below, complete = Path(root).resolve(), [], True
    for entry in entries:
        try:
            # The path of the worktree's .git file; relative if Git is set so.
            link = (entry / "gitdir").read_text("utf-8").strip()
        except (OSError, ValueError):
            link = ""
        if not link:  # Git is still adding it: look again next time
            complete = False
            continue
        worktree = Path(entry, link).parent.resolve()
        if worktree != top and worktree.is_relative_to(top):
            below.append(worktree.relative_to(top).as_posix())
    if complete:
        _listed[folder] = (key, below)
    return below


def is_project(root, worktree):
    return Path(root, worktree, ".serena/project.yml").is_file()


def is_separate(root, relative_path):
    """True for a path in a worktree that is a Serena project of its own."""
    worktrees = worktrees_below(root)
    if not worktrees:
        return False
    path = f"{PurePath(relative_path).as_posix()}/"
    return any(
        path.startswith(f"{worktree}/") and is_project(root, worktree)
        for worktree in worktrees
    )


def ty_excludes(root):
    """The same worktrees as patterns for ty, which wants most signs escaped."""
    return [
        re.sub(r"([^\w./-])", r"\\\1", worktree)
        for worktree in worktrees_below(root)
        if is_project(root, worktree)
    ]


def install_worktrees():
    """Apply every patch or none; raise when upstream renamed a symbol."""
    global _installed
    if _installed:
        return
    missing = [
        f"{owner.__name__}.{name}"
        for owner, names in REQUIRED_MEMBERS.items()
        for name in names
        if not hasattr(owner, name)
    ]
    if missing:
        raise RuntimeError("upstream no longer defines: " + ", ".join(missing))
    project_ignores = Project._is_ignored_relative_path
    server_ignores = SolidLanguageServer.is_ignored_path
    ty_params = TyLanguageServer._create_base_initialize_params

    def _project_ignores(self, relative_path, *args, **kwargs):
        return is_separate(self.project_root, relative_path) or project_ignores(
            self, relative_path, *args, **kwargs
        )

    def _server_ignores(self, relative_path, *args, **kwargs):
        return is_separate(self.repository_root_path, relative_path) or server_ignores(
            self, relative_path, *args, **kwargs
        )

    def _ty_params(self):
        params = ty_params(self)
        # Serena drops what ty finds there, but ty would still read every copy.
        if excludes := ty_excludes(self.repository_root_path):
            params["initializationOptions"] = {
                "configuration": {"src": {"exclude": excludes}}
            }
        return params

    Project._is_ignored_relative_path = _project_ignores
    SolidLanguageServer.is_ignored_path = _server_ignores
    TyLanguageServer._create_base_initialize_params = _ty_params
    _installed = True
