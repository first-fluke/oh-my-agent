"""Places outside the project: Serena's own code around invented answers.

Paths compare differently on each system, so CI runs this on all of them.
"""

import importlib.util
import os
import tempfile
import unittest
from pathlib import Path, PurePath
from unittest import mock

from solidlsp import SolidLanguageServer
from solidlsp.ls_config import LanguageServerConfig, LanguageServerId
from solidlsp.settings import SolidLSPSettings

SOURCE = Path(__file__).resolve().parents[2] / "cli/assets/serena/oma_outside.py"
spec = importlib.util.spec_from_file_location("oma_outside_test", SOURCE)
adapter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adapter)

FUNCTION = "function use() {\n  return 1\n}\n"
RANGE = {"start": {"line": 0, "character": 9}, "end": {"line": 2, "character": 1}}
ASKED = "src/asked.ts", 0, 9


class FakeServer(SolidLanguageServer):
    """A server that says what a test wants about files with one function each."""

    def __init__(self, root, data, configured=()):
        super().__init__(
            LanguageServerConfig(
                LanguageServerId.TYPESCRIPT, additional_workspace_folders=[*configured]
            ),
            str(root),
            None,
            "typescript",
            SolidLSPSettings(solidlsp_dir=str(data), project_data_path=str(data)),
        )
        self.server_started = True
        self._has_waited_for_cross_file_references = True

    def _create_language_server_interface(self, _logging):
        server = mock.MagicMock()
        server.send.document_symbol.side_effect = lambda _: [
            {"name": "use", "kind": 12, "range": RANGE, "selectionRange": RANGE}
        ]
        return server

    def _create_base_initialize_params(self):
        return {}

    def _start_server(self):
        pass

    def names(self, *uris):
        """Have the server name these places, whatever it is asked for."""
        places = [{"uri": uri, "range": RANGE} for uri in uris]
        links = [
            {"targetUri": uri, "targetRange": RANGE, "targetSelectionRange": RANGE}
            for uri in uris
        ]
        self.server.send.references.return_value = places
        self.server.send.implementation.return_value = links
        self.server.send.definition.return_value = links


class OutsidePlacesTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        # On macOS and Windows this folder has another name, too.
        self.other_name = Path(temp.name)
        self.top = self.other_name.resolve()
        self.root = self.top / "repository/app"
        (self.top / "repository/.git").mkdir(parents=True)
        self.place("repository/app/src/asked.ts")
        self.inside = self.place("repository/app/src/use.ts")
        self.sibling = self.place("repository/sibling/use.ts")
        self.configured = self.place("configured/use.ts")
        self.installed = self.place("installed/use.ts")
        for owner, names in adapter.REQUIRED_MEMBERS.items():
            for name in names:
                self.patch(owner, name, getattr(owner, name))
        self.install()
        self.server = self.start("../../configured")

    def patch(self, owner, name, value):
        patch = mock.patch.object(owner, name, value)
        patch.start()
        self.addCleanup(patch.stop)

    def install(self):
        self.patch(adapter, "_installed", False)
        adapter.install_outside()

    def start(self, *configured):
        return FakeServer(self.root, self.top / "data", configured)

    def place(self, path):
        """The URI of a file, by the name given for it here."""
        path = self.top / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(FUNCTION)
        return path.as_uri()

    def link(self, name, target):
        try:
            (self.top / name).symlink_to(self.top / target, target_is_directory=True)
        except OSError as error:
            self.skipTest(f"no links without a special right: {error}")

    def answer(self, *uris):
        """The files in an answer when the language server names these places."""
        self.server.names(*uris)
        uses = self.server.request_referencing_symbols(*ASKED)
        implementations = self.server.request_implementing_symbols(*ASKED)
        paths = self.paths(implementations)
        self.assertEqual(self.paths(use.symbol for use in uses), paths)
        return paths

    def paths(self, symbols):
        paths = [symbol["location"]["relativePath"] for symbol in symbols]
        return [PurePath(path).as_posix() for path in paths]

    def test_places_elsewhere_are_left_out_and_the_rest_is_answered(self):
        similar = self.place("repository-2/use.ts")
        places = self.installed, self.inside, self.sibling, similar, self.configured
        self.assertEqual(
            self.answer(*places),
            ["src/use.ts", "../sibling/use.ts", "../../configured/use.ts"],
        )
        self.assertEqual(self.answer(self.installed), [])

    def test_without_git_only_the_project_and_configured_folders_count(self):
        (self.top / "repository/.git").rmdir()
        self.assertEqual(
            self.answer(self.sibling, self.inside, self.configured),
            ["src/use.ts", "../../configured/use.ts"],
        )

    def test_a_link_to_a_known_folder_is_another_name_for_it(self):
        self.link("app-link", "repository/app")
        self.link("sibling-link", "repository/sibling")
        self.link("configured-link", "configured")
        self.link("installed-link", "installed")
        names = "app-link/src", "sibling-link", "configured-link", "installed-link"
        self.assertEqual(
            self.answer(*(self.place(f"{name}/use.ts") for name in names)),
            ["src/use.ts", "../sibling/use.ts", "../../configured/use.ts"],
        )

    def test_a_link_in_the_project_belongs_to_it_wherever_it_leads(self):
        self.link("repository/app/linked", "installed")
        place = self.place("repository/app/linked/use.ts")
        self.assertEqual(self.answer(place), ["linked/use.ts"])

    def test_the_project_by_the_other_name_of_the_temporary_folder(self):
        place = (self.other_name / "repository/app/src/use.ts").as_uri()
        self.assertEqual(self.answer(place), ["src/use.ts"])

    def test_letter_case_counts_only_where_it_does_for_the_file_system(self):
        for name in ("repository/app/src", "repository/sibling", "configured"):
            with self.subTest(name):
                first, *rest = Path(name).parts
                place = self.place(Path(first.upper(), *rest, "use.ts"))
                same = os.path.samefile(self.top / first, self.top / first.upper())
                self.assertEqual(len(self.answer(place)), 1 if same else 0)
        place = self.place("REPOSITORY/app/src/use.ts")
        self.assertEqual(self.answer(place), ["src/use.ts"] if same else [])

    @unittest.skipUnless(os.name == "nt", "has drive letters")
    def test_a_drive_letter_is_the_same_however_it_is_written(self):
        for uri, expected in [
            (self.inside, ["src/use.ts"]),
            (self.sibling, ["../sibling/use.ts"]),
            (self.configured, ["../../configured/use.ts"]),
            (self.installed, []),
        ]:
            drive, path = uri.removeprefix("file:///").split(":", 1)
            for written in (f"{drive.lower()}%3A", f"{drive.lower()}:", f"{drive}%3A"):
                with self.subTest(uri, written=written):
                    self.assertEqual(self.answer(f"file:///{written}{path}"), expected)

    def test_a_declaration_is_found_in_the_project_or_said_to_be_elsewhere(self):
        self.server.names(self.installed, self.inside)
        found = self.server.request_defining_symbol(*ASKED)
        self.assertEqual(self.paths([found]), ["src/use.ts"])
        self.server.names(self.installed)
        with self.assertRaises(ValueError) as raised:
            self.server.request_defining_symbol(*ASKED)
        place = self.top / "installed/use.ts"
        self.assertIn(f"{place}, line 0", str(raised.exception))
        self.server.names()
        self.assertIsNone(self.server.request_defining_symbol(*ASKED))

    def test_who_only_counts_places_gets_those_elsewhere_too(self):
        self.server.names(self.installed, self.inside)
        # As safe delete does; the second time after a question that left one out.
        for _ in range(2):
            self.assertEqual(len(self.server.request_references(*ASKED)), 2)
            self.assertEqual(self.answer(self.installed, self.inside), ["src/use.ts"])

    def test_a_companion_uses_the_folders_of_the_server_that_is_asked(self):
        companion = self.start()
        companion.names(self.installed, self.configured)
        self.server.request_references = companion.request_references
        [use] = self.server.request_referencing_symbols(*ASKED)
        self.assertEqual(self.paths([use.symbol]), ["../../configured/use.ts"])

    def test_a_serena_that_handles_such_places_itself_is_left_alone(self):
        for own in (None, {"relativePath": None, "range": RANGE, "external": True}):
            with self.subTest(own):
                owner = SolidLanguageServer.SymbolLocationRequest
                self.patch(owner, "convert_location_item", lambda *_, **__: own)
                self.install()
                self.server.names(self.installed)
                self.assertIsNone(self.server.request_defining_symbol(*ASKED))

    def test_a_serena_without_one_of_the_members_stays_as_it_is(self):
        owner = SolidLanguageServer.SymbolLocationRequest
        convert = owner.convert_location_item
        required = {**adapter.REQUIRED_MEMBERS, SolidLanguageServer: ("gone",)}
        self.patch(adapter, "REQUIRED_MEMBERS", required)
        with self.assertRaisesRegex(RuntimeError, "SolidLanguageServer.gone"):
            self.install()
        self.assertIs(owner.convert_location_item, convert)


if __name__ == "__main__":
    unittest.main()
