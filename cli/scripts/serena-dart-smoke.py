"""Run the Dart diagnostics client against an isolated Serena REPL daemon."""

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory
import time
from urllib.error import HTTPError, URLError
from urllib.request import ProxyHandler, build_opener


CLIENT = Path(__file__).resolve().parents[1] / "assets/serena/dart_check.py"


def wait_for_listener(daemon, url):
    opener = build_opener(ProxyHandler({}))
    deadline = time.monotonic() + 20
    while daemon.poll() is None and time.monotonic() < deadline:
        try:
            with opener.open(url, timeout=1):
                return
        except HTTPError:
            # An MCP endpoint can reject GET before a session exists.
            return
        except (TimeoutError, URLError):
            time.sleep(0.1)
    raise RuntimeError("Serena did not start its HTTP listener")


def stop(daemon):
    try:
        if os.name == "posix":
            os.killpg(daemon.pid, signal.SIGTERM)
        else:
            daemon.terminate()
    except ProcessLookupError:
        pass
    try:
        daemon.wait(timeout=4)
    except subprocess.TimeoutExpired:
        if os.name == "posix":
            os.killpg(daemon.pid, signal.SIGKILL)
        else:
            daemon.kill()
        daemon.wait(timeout=4)


def run_smoke(serena, python, dart):
    env = {
        **os.environ,
        "NO_PROXY": "127.0.0.1,localhost",
        "DART_SUPPRESS_ANALYTICS": "true",
        "PYTHONDONTWRITEBYTECODE": "1",
    }
    preflight = subprocess.run(
        [str(python), "-c",
         "from importlib.metadata import version\n"
         "from serena.tools import GetDartProjectDiagnosticsTool\n"
         "from solidlsp.language_servers.dart_language_server import DartLanguageServer\n"
         "assert version('serena-agent').startswith('2.')\n"
         "assert DartLanguageServer._setup_runtime_dependencies.__module__ == 'serena.tools.oma_dart'"],
        env=env, capture_output=True, text=True, timeout=10,
    )
    if preflight.returncode:
        raise RuntimeError(
            "The Serena interpreter needs Serena v2 and the installed OMA Dart adapter.\n"
            + preflight.stderr.strip()
        )
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    url = f"http://127.0.0.1:{port}/mcp"

    with TemporaryDirectory(prefix="oma-dart-repl-smoke-") as directory:
        scratch = Path(directory).resolve()
        project = scratch / "project"
        serena_home = scratch / "serena"
        env["SERENA_HOME"] = str(serena_home)
        (project / ".serena").mkdir(parents=True)
        (project / ".dart_tool").mkdir()
        (project / "lib").mkdir()
        serena_home.mkdir()
        (serena_home / "serena_config.yml").write_text(
            "web_dashboard: false\ngui_log_window: false\nprojects: []\n"
            f"trusted_project_path_patterns: [{json.dumps(str(project))}]\n"
        )
        (project / ".serena/project.yml").write_text(
            "project_name: oma-dart-repl-smoke\nlanguage_servers: [dart]\n"
            f"ls_specific_settings:\n  dart:\n    dart_executable: {json.dumps(str(dart))}\n"
        )
        (project / "pubspec.yaml").write_text(
            'name: oma_dart_repl_smoke\nenvironment:\n  sdk: ">=3.0.0 <4.0.0"\n'
        )
        (project / ".dart_tool/package_config.json").write_text(json.dumps({
            "configVersion": 2,
            "packages": [{
                "name": "oma_dart_repl_smoke",
                "rootUri": "../",
                "packageUri": "lib/",
                "languageVersion": "3.0",
            }],
        }))
        source = project / "lib/main.dart"
        source.write_text("void main() {\n  int value = 'wrong';\n  print(value);\n}\n")
        context = scratch / "oma.yml"
        context.write_text(
            "name: oma\ndescription: Dart smoke fixture\nprompt: ''\nsingle_project: true\n"
            "fixed_tools: [initial_instructions, serena_repl]\n"
        )
        with (scratch / "serena.log").open("w+") as log:
            daemon = subprocess.Popen(
                [str(serena), "start-mcp-server", "--project", str(project),
                 "--context", str(context), "--add-mode", "no-memories",
                 "--agent-interface", "repl", "--transport", "streamable-http",
                 "--host", "127.0.0.1", "--port", str(port),
                 "--enable-web-dashboard", "false", "--open-web-dashboard", "false"],
                cwd=project, env=env, stdout=log, stderr=log,
                start_new_session=os.name == "posix",
            )
            client = [
                str(python), str(CLIENT), "--root", str(project), "--url", url,
                "--dart-sdk", str(dart), "--timeout", "30",
            ]

            def check(package, expected_exit, expected_text):
                result = subprocess.run(
                    client + ["--project", package], cwd=project, env=env,
                    capture_output=True, text=True, timeout=35,
                )
                output = (result.stdout + result.stderr).strip()
                if result.returncode != expected_exit or expected_text not in output:
                    raise RuntimeError(
                        f"Expected exit {expected_exit} with {expected_text!r}, "
                        f"got exit {result.returncode}:\n{output}"
                    )
                print(f"exit {result.returncode}: {output}")

            try:
                wait_for_listener(daemon, url)
                check(".", 1, "invalid_assignment")
                source.write_text("void main() {\n  int value = 42;\n  print(value);\n}\n")
                check(".", 0, "0 issue(s)")
                check("missing", 2, "ValueError: Expected a pub package inside the active project")
            except (RuntimeError, subprocess.TimeoutExpired):
                log.seek(0)
                print(log.read()[-8000:], file=sys.stderr)
                raise
            finally:
                stop(daemon)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        epilog="Requires Serena v2 with the OMA Dart adapter already installed. "
        "Uses a temporary project and a loopback MCP server.",
    )
    parser.add_argument("--dart-sdk", type=Path, required=True, help="Path to the installed Dart executable")
    parser.add_argument("--serena", default="serena", help="Serena executable (default: serena on PATH)")
    parser.add_argument(
        "--serena-python", type=Path,
        help="Python from the same Serena environment (default: next to the Serena executable)",
    )
    args = parser.parse_args()
    try:
        executable = shutil.which(args.serena)
        if not executable:
            raise ValueError(f"Cannot find Serena executable {args.serena!r}")
        serena = Path(executable).resolve(strict=True)
        python = args.serena_python or serena.with_name("python.exe" if os.name == "nt" else "python")
        # Keep the interpreter path inside its virtual environment.
        python = python.absolute()
        if not python.is_file():
            raise ValueError(f"Cannot find Serena Python at {python}; pass --serena-python")
        run_smoke(serena, python, args.dart_sdk.resolve(strict=True))
    except (OSError, RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
        parser.exit(1, f"Serena Dart smoke failed: {error}\n")


if __name__ == "__main__":
    main()
