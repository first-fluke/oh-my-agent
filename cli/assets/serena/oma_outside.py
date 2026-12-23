"""Answer although a language server also names places elsewhere (Serena 2.x).

Installed as serena.tools.oma_outside. What uses, implements or declares a symbol can
be in an installed package or an SDK: in Dart for every method that overrides one of
Flutter. Serena means to skip such a place, but recognizes only one on another Windows
drive. It opens the others, and its own check then fails the whole question with
"outside of configured workspaces".

Now that check decides what is left out. Here it also accepts the rest of the
repository, for a project that is a folder of one, and folders that are configured in
another letter case.

Only questions that open what they find go without the places elsewhere. Safe delete
counts them, because a method that only Flutter calls is in use.
"""

import logging
import os
from contextvars import ContextVar
from dataclasses import replace
from functools import lru_cache
from pathlib import Path

from solidlsp import SolidLanguageServer
from solidlsp.ls_utils import PathUtils

LocationRequest = SolidLanguageServer.SymbolLocationRequest
WorkspaceStatus = SolidLanguageServer.PathWorkspaceStatus

# Upstream members the patches replace or call.
REQUIRED_MEMBERS = {
    SolidLanguageServer: (
        "request_defining_symbol",
        "request_implementing_symbols",
        "request_referencing_symbols",
    ),
    LocationRequest: ("convert_location_item",),
    WorkspaceStatus: ("from_abs_resolved_path",),
    PathUtils: ("uri_to_path",),
}

log = logging.getLogger(__name__)

# The language server that opens what it finds, and the places it leaves out.
_question = ContextVar("oma_question", default=None)
_installed = False


@lru_cache
def checkout(root):
    """The folder of the repository around `root`; without Git, `root` itself."""
    root = Path(root)
    folders = (root, *root.parents)
    return next((folder for folder in folders if (folder / ".git").exists()), root)


def name_below(top, path):
    """A resolved path by its name below the folder `top`, or None if it is not there.

    The file system decides: it can know one folder by names in different letter case.
    """
    depth = len(top.parts)
    folder = Path(*path.parts[:depth])
    try:
        if folder == top or os.path.samefile(folder, top):
            return top.joinpath(*path.parts[depth:])
    except OSError:
        pass  # one of the two is not there
    return None


def is_known(ls, path):
    """Whether a resolved path is in a configured folder or in the repository."""
    folders = getattr(ls, "_abs_workspace_folders_all", ())
    folders = [Path(folder) for folder in folders]
    folders.append(checkout(ls.repository_root_path))
    return any(name_below(folder, path) for folder in folders)


def install_outside():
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
    convert = LocationRequest.convert_location_item
    status_of = WorkspaceStatus.from_abs_resolved_path

    def _status_of(_cls, path, ls):
        status = status_of(path, ls)
        if status.is_in_workspace_folder or not is_known(ls, path):
            return status
        return replace(status, is_in_workspace_folder=True)

    def _convert(self, item, *args, **kwargs):
        # A server for Svelte or Astro asks one for TypeScript, which does not know
        # the configured folders. The one that is asked opens the files.
        ls, left_out = _question.get() or (self.language_server, None)
        key = "uri" if "uri" in item else "targetUri"
        uri = item.get(key, "")
        path = Path(PathUtils.uri_to_path(uri)) if uri.startswith("file:") else None
        if path is None or path.is_relative_to(ls.repository_root_path):
            return convert(self, item, *args, **kwargs)
        path = path.resolve()
        # The project's own name for a file is the one its ignore rules are about.
        path = name_below(Path(ls.repository_root_path), path) or path
        if WorkspaceStatus.from_abs_resolved_path(path, ls).is_in_workspace_folder:
            return convert(self, {**item, key: path.as_uri()}, *args, **kwargs)
        location = convert(self, item, *args, **kwargs)
        # A later Serena may skip such a place or return it without a relative path.
        if left_out is None or not location or location.get("relativePath") is None:
            return location
        # Counted from 0, as in all of Serena's answers.
        left_out.append(f"{path}, line {location['range']['start']['line']}")
        return None

    def opening(request):
        def _request(self, *args, **kwargs):
            left_out = []
            token = _question.set((self, left_out))
            try:
                found = request(self, *args, **kwargs)
            finally:
                _question.reset(token)
            if left_out:
                message = "Left out %d places outside the project, such as %s"
                log.info(message, len(left_out), left_out[0])
                if found is None:  # a declaration: there is no rest to answer
                    raise ValueError(f"Declared outside the project: {left_out[0]}")
            return found

        return _request

    LocationRequest.convert_location_item = _convert
    WorkspaceStatus.from_abs_resolved_path = classmethod(_status_of)
    for name in REQUIRED_MEMBERS[SolidLanguageServer]:
        original = getattr(SolidLanguageServer, name)
        setattr(SolidLanguageServer, name, opening(original))
    _installed = True
