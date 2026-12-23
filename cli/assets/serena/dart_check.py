"""Read-only hook client for the project's already-running Serena daemon."""

import argparse
import asyncio
import inspect
import json
import subprocess
import sys
from pathlib import Path

from mcp import ClientSession

try:  # mcp 1.x
    from mcp.client.streamable_http import (
        streamablehttp_client as _streamable_http_client,
    )
except ImportError:  # mcp 2.x renamed the transport
    from mcp.client.streamable_http import (
        streamable_http_client as _streamable_http_client,
    )

# The Dart query keeps no variables between calls and shares one Serena cache entry.
DART_REPL_SESSION = "oma-dart-diagnostics"


def streamable_http_client(url, timeout):
    """Yield (read, write) streams for both mcp 1.x (3-tuple) and 2.x (2-tuple)."""
    parameters = inspect.signature(_streamable_http_client).parameters
    if "timeout" in parameters:
        return _streamable_http_client(
            url, timeout=timeout, sse_read_timeout=timeout
        )
    return _streamable_http_client(url)


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args])


def check_index(root, package):
    # Whole-project diagnostics are only an index check when that whole scope
    # matches disk. Never stash/rewrite a concurrent worker's files.
    changes = git(root, "diff", "--name-only", "-z", "--", package)
    untracked = git(
        root, "ls-files", "--others", "--exclude-standard", "-z", "--", package
    )
    relevant = [
        p.decode()
        for p in (changes + untracked).split(b"\0")
        if p and (p.endswith((b".dart", b".yaml", b".yml", b".lock")))
    ]
    if relevant:
        raise ValueError(
            "Mobile analysis inputs differ from the index: " + ", ".join(relevant[:10])
        )
    return git(root, "ls-files", "--stage", "-z", "--", package)


def parse_repl_result(response):
    blocks = [
        block.text for block in response.content if getattr(block, "type", "") == "text"
    ]
    if getattr(response, "is_error", getattr(response, "isError", False)):
        detail = "\n".join(blocks).strip()[:1000]
        raise ValueError(
            f"Serena analysis failed: {detail}" if detail else "Serena analysis failed"
        )
    if len(blocks) != 1 or len(response.content) != 1:
        raise ValueError("Unexpected Serena response")
    try:
        return json.loads(blocks[0])
    except json.JSONDecodeError:
        # Serena returns Python exceptions as ordinary REPL text.
        raise ValueError(f"Serena REPL failed: {blocks[0].strip()[:1000]}") from None


def validate_result(result, root, package, expected_sdk):
    if not isinstance(result, dict):
        raise ValueError("Malformed Serena diagnostics response")
    if result.get("complete") is not True or result.get("scope") != package:
        raise ValueError(
            "Serena did not return completed analysis for the requested package"
        )
    if result.get("project_root") != str(root):
        raise ValueError("Serena returned diagnostics for a different repository")
    executable = result.get("sdk_executable")
    sdk_version = result.get("sdk_version")
    if not isinstance(executable, str) or not executable:
        raise ValueError("Serena did not identify the Dart SDK executable")
    if Path(executable).resolve() != expected_sdk:
        raise ValueError(
            "Serena uses a different Dart SDK; restart it with the project SDK"
        )
    diagnostics = result.get("diagnostics")
    if (
        not isinstance(diagnostics, dict)
        or not isinstance(sdk_version, str)
        or not sdk_version
    ):
        raise ValueError("Malformed Serena diagnostics response")
    return diagnostics, sdk_version


def diagnostic_messages(diagnostics, package):
    for path, entries in diagnostics.items():
        file = Path(path)
        if (
            not path
            or file.is_absolute()
            or ".." in file.parts
            or not file.is_relative_to(package)
            or not isinstance(entries, list)
        ):
            raise ValueError("Malformed Serena diagnostic path or list")
        for entry in entries:
            if not isinstance(entry, dict):
                raise ValueError("Malformed Serena diagnostic entry")
            location = entry.get("range")
            start = location.get("start") if isinstance(location, dict) else None
            line = start.get("line") if isinstance(start, dict) else None
            severity = entry.get("severity", 1)
            message = entry.get("message")
            if (
                type(line) is not int
                or line < 0
                or type(severity) is not int
                or severity not in (1, 2, 3, 4)
                or not isinstance(message, str)
            ):
                raise ValueError(
                    "Malformed Serena diagnostic location, severity or message"
                )
            if severity <= 3:
                yield f"{path}:{line + 1}: {entry.get('code', 'diagnostic')}: {message}"


async def run(args):
    root = Path(args.root).resolve() if args.root else Path(
        git(Path.cwd(), "rev-parse", "--show-toplevel").decode().strip()
    ).resolve()
    package = str((root / args.project).resolve().relative_to(root))
    sdk = Path(args.dart_sdk).expanduser().resolve(strict=True)
    index = check_index(root, package) if args.staged else None
    url = args.url
    async with streamable_http_client(url, args.timeout) as streams:
        read, write = streams[0], streams[1]
        async with ClientSession(read, write) as session:
            await session.initialize()
            code = f"""\
__import__(
    "serena.tools.oma_dart", fromlist=["GetDartProjectDiagnosticsTool"]
).GetDartProjectDiagnosticsTool(
    s.cfg.get_current_config.get_implementation_().__self__._agent
).apply({package!r}, {args.timeout})
"""
            response = await session.call_tool(
                "serena_repl",
                {"session": DART_REPL_SESSION, "code": code},
            )
            result = parse_repl_result(response)
    diagnostics, sdk_version = validate_result(result, root, package, sdk)
    if args.staged and index != check_index(root, package):
        raise ValueError("Git index changed during analysis; retry")
    messages = list(diagnostic_messages(diagnostics, Path(package)))
    for message in messages:
        print(message)
    print(f"Serena Dart: analysis complete, {len(messages)} issue(s); {sdk_version}")
    return 1 if messages else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", default="apps/mobile")
    parser.add_argument("--root")
    parser.add_argument("--url", required=True)
    parser.add_argument(
        "--dart-sdk", required=True, help="Project Dart executable (not a mise shim)"
    )
    parser.add_argument("--timeout", type=int, default=60)
    parser.add_argument("--staged", action="store_true")
    args = parser.parse_args()
    # A hook reads this output through a pipe, where Windows would use its ANSI
    # code page and fail on a path that the page cannot express.
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8")
    if not 1 <= args.timeout <= 120:
        parser.error("--timeout must be between 1 and 120")
    try:
        return asyncio.run(asyncio.wait_for(run(args), timeout=args.timeout))
    except (Exception, KeyboardInterrupt) as error:

        def details(exc):
            children = getattr(exc, "exceptions", None)
            return (
                "; ".join(details(child) for child in children)
                if children
                else str(exc) or type(exc).__name__
            )

        print(f"Serena Dart check incomplete: {details(error)}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
