"""Worktrees inside a checkout, with real ones from Git."""

import importlib.util
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from serena.project import Project
from solidlsp import SolidLanguageServer
from solidlsp.language_servers.ty_server import TyLanguageServer

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena/oma_worktrees.py"
spec = importlib.util.spec_from_file_location("oma_worktrees_test", SOURCE)
adapter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adapter)

GIT = ["git", "-c", "user.name=test", "-c", "user.email=test@example.com"]
GIT += ["-c", "commit.gpgsign=false"]


class WorktreeTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve() / "main"
        (self.root / ".serena").mkdir(parents=True)
        (self.root / ".serena/project.yml").write_text("project_name: main\n")
        self.git("init", "-q")
        self.git("add", "--force", ".")
        self.git("commit", "-q", "-m", "first")

    def git(self, *arguments):
        subprocess.run([*GIT, *arguments], cwd=self.root, check=True)

    def add(self, path):
        self.git("worktree", "add", "-q", "--detach", path)

    def separate(self, *paths, root=None):
        root = str(root or self.root)
        return [path for path in paths if adapter.is_separate(root, path)]

    def test_a_worktree_with_a_project_file_is_left_out(self):
        self.assertEqual(self.separate("src/a.ts"), [])
        self.add("trees/one")
        self.add("trees/shared")
        self.add("../outside")
        # A session in this one is served by the main checkout.
        (self.root / "trees/shared/.serena/project.yml").unlink()
        self.assertEqual(
            self.separate(
                os.path.join("trees", "one"),
                os.path.join("trees", "one", "src", "a.ts"),
                "trees/shared/src/a.ts",
                "trees/one-more/a.ts",
                "trees",
                "src/a.ts",
            ),
            [
                os.path.join("trees", "one"),
                os.path.join("trees", "one", "src", "a.ts"),
            ],
        )

    def test_worktrees_that_come_and_go_count_at_once(self):
        self.add("one")
        self.assertEqual(self.separate("one/a.ts", "two/a.ts"), ["one/a.ts"])
        self.add("two")
        self.assertEqual(
            self.separate("one/a.ts", "two/a.ts"), ["one/a.ts", "two/a.ts"]
        )
        self.git("worktree", "remove", "--force", "one")
        self.assertEqual(self.separate("one/a.ts", "two/a.ts"), ["two/a.ts"])

    def test_a_worktree_is_a_whole_project_itself(self):
        self.add("one")
        self.add("one/inner")
        one = self.root / "one"
        self.assertEqual(
            self.separate("a.ts", "one/a.ts", "inner/a.ts", root=one), ["inner/a.ts"]
        )

    def test_a_folder_without_git_has_none(self):
        plain = self.root.parent / "plain"
        plain.mkdir()
        self.assertEqual(self.separate("a.ts", root=plain), [])

    def test_serena_and_ty_are_told(self):
        for owner, name, value in [
            (Project, "_is_ignored_relative_path", lambda *_, **__: False),
            (SolidLanguageServer, "is_ignored_path", lambda *_, **__: False),
            (TyLanguageServer, "_create_base_initialize_params", lambda _: {}),
            (adapter, "_installed", False),
        ]:
            patch = mock.patch.object(owner, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        adapter.install_worktrees()
        project = SimpleNamespace(project_root=str(self.root))
        server = SimpleNamespace(repository_root_path=str(self.root))
        self.assertEqual(TyLanguageServer._create_base_initialize_params(server), {})
        self.add("a (b)")
        for path, ignored in [("a (b)/x.py", True), ("x.py", False)]:
            self.assertEqual(
                Project._is_ignored_relative_path(project, path, is_file=True), ignored
            )
            self.assertEqual(SolidLanguageServer.is_ignored_path(server, path), ignored)
        self.assertEqual(
            TyLanguageServer._create_base_initialize_params(server),
            {
                "initializationOptions": {
                    "configuration": {"src": {"exclude": ["a\\ \\(b\\)"]}}
                }
            },
        )


if __name__ == "__main__":
    unittest.main()
