"""The compilers in the folder that OMA_CODE_TOOLS names, checked against pinned hashes: `ty/ty` from PyPI, which `oma-code` starts, and `tsrs/tsrs` from npm for its tests."""
import base64
import hashlib
import http.client
import io
import json
import pathlib
import platform
import shutil
import sys
import tarfile
import time
import urllib.request
import zipfile

HERE = pathlib.Path(__file__).resolve().parent


def here():
    system = {"linux": "linux", "win32": "win32", "darwin": "darwin"}[sys.platform]
    return f"{system}-{'arm64' if platform.machine().lower() in ('arm64', 'aarch64') else 'x64'}"


def dart():
    """The Dart of the Flutter on the PATH, for a program that is not told by OMA_CODE_DART"""
    flutter = shutil.which("flutter")
    sdk = pathlib.Path(flutter).resolve().parent / "cache" / "dart-sdk" / "bin" if flutter else None
    return next((str(file) for file in (sdk / "dart.exe", sdk / "dart") if file.is_file()), None) if sdk else None


def read(url, tries=3, pause=5):
    """A connection can be cut at any moment, so there is more than one try."""
    while True:
        tries -= 1
        try:
            with urllib.request.urlopen(url, timeout=120) as reply:
                return reply.read()
        except (OSError, http.client.HTTPException) as error:
            if not tries:
                raise
            print(f"{url}: {error!r}, once more in {pause} s", file=sys.stderr)
            time.sleep(pause)


def download(pin):
    data = read(pin["url"])
    wanted = pin.get("sha256") or base64.b64decode(pin["sha512"]).hex()
    found = hashlib.new("sha256" if "sha256" in pin else "sha512", data).hexdigest()
    if found != wanted:
        raise SystemExit(f"{pin['url']} has the hash {found}, not {wanted}")
    return data


def fetch(folder):
    """Does nothing for a tool that is there in this version."""
    pins, folder = json.loads((HERE / "tools.json").read_text(encoding="utf-8")), pathlib.Path(folder)
    for tool, pin in pins["platforms"][here()].items():
        home, version = folder / tool, pins["versions"][tool]
        stamp = home / ".version"
        if stamp.is_file() and stamp.read_text(encoding="utf-8") == version:
            continue
        shutil.rmtree(home, ignore_errors=True)
        home.mkdir(parents=True)
        data = download(pin)
        if tool == "tsrs":  # package/tsrs and the lib.*.d.ts beside it; for Windows also a copy of it with another name
            with tarfile.open(fileobj=io.BytesIO(data)) as archive:
                for member in archive.getmembers():
                    path = pathlib.PurePosixPath(member.name)
                    if member.isfile() and path.parts[0] == "package" and ".." not in path.parts and path.name != "tsgo.exe":
                        write(home.joinpath(*path.parts[1:]), archive.extractfile(member).read(), member.mode & 0o111)
        else:  # ty-1.5.0.data/scripts/ty
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                name = next(n for n in archive.namelist() if n.endswith(("/scripts/ty", "/scripts/ty.exe")))
                write(home / name.rpartition("/")[2], archive.read(name), True)
        stamp.write_text(version, encoding="utf-8")
        print(f"{tool} {version} in {home}")


def write(path, data, runs):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    if runs:
        path.chmod(0o755)
