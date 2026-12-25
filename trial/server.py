"""Talks to the analysis server of a Dart SDK. Only for trials."""
import json
import os
import subprocess
import time


class Server:
    def __init__(self, sdk, state, cwd, plugins=True, log=None):
        self.begin = time.monotonic()
        self.state = state
        self.log = log
        snapshots = f"{sdk}/bin/snapshots"
        aot = f"{snapshots}/analysis_server_aot.dart.snapshot"
        end = ".exe" if os.name == "nt" else ""
        if os.path.isfile(aot) and os.path.isfile(f"{sdk}/bin/dartaotruntime{end}"):
            program = [f"{sdk}/bin/dartaotruntime{end}", aot]
        else:
            program = [f"{sdk}/bin/dart{end}", f"{snapshots}/analysis_server.dart.snapshot"]
        environment = dict(os.environ)
        environment["ANALYZER_STATE_LOCATION_OVERRIDE"] = state
        arguments = [f"--dart-sdk={sdk}", "--protocol=analyzer", "--client-id=trial", "--suppress-analytics"]
        if not plugins:
            arguments.append("--no-plugins")
        arguments += os.environ.get("TRIAL_OPTIONS", "").split()
        self.process = subprocess.Popen(
            program + arguments, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=environment, cwd=cwd
        )
        self.number = 0
        self.answers = {}
        self.said = {}
        self.busy = None
        self.order = []

    def ask(self, method, params=None):
        self.number += 1
        one = {"id": str(self.number), "method": method, "params": params}
        self.process.stdin.write(json.dumps(one).encode() + b"\n")
        self.process.stdin.flush()
        return str(self.number)

    def read(self):
        while True:
            line = self.process.stdout.readline()
            if not line:
                raise SystemExit("the server is gone")
            if line.startswith(b"{"):
                break
        said = json.loads(line)
        at = time.monotonic() - self.begin
        if "id" in said:
            self.answers[said["id"]] = said
            what = f"answer {said['id']}" + (" error" if "error" in said else "")
        elif said["event"] == "analysis.errors":
            params = said["params"]
            self.said[params["file"]] = params["errors"]
            what = f"errors {os.path.basename(params['file'])} {[one['code'] for one in params['errors']]}"
        elif said["event"] == "server.status":
            what = f"status {json.dumps(said['params'])}"
            if "analysis" in said["params"]:
                self.busy = said["params"]["analysis"]["isAnalyzing"]
        elif said["event"] == "server.error":
            what = "failure " + said["params"]["message"][:300]
        else:
            what = said["event"]
        self.order.append(what)
        if self.log:
            print(f"{at:7.3f}  {what[:200]}")

    def wait(self, one):
        while one not in self.answers:
            self.read()
        return self.answers.pop(one)

    def do(self, method, params=None):
        return self.wait(self.ask(method, params))

    def folder(self, folder):
        """What is wrong in a folder, as the server says it by itself."""
        self.do("server.setSubscriptions", {"subscriptions": ["STATUS"]})
        self.do("analysis.setAnalysisRoots", {"included": [], "excluded": []})
        self.said = {}
        self.do("analysis.setAnalysisRoots", {"included": [folder], "excluded": []})
        self.do("server.getVersion")
        while self.busy:
            self.read()
        return dict(self.said)

    def files(self, paths):
        """What is wrong in some files, each asked for."""
        self.do("analysis.setAnalysisRoots", {"included": [paths[0]], "excluded": []})
        asked = [(path, self.ask("analysis.getErrors", {"file": path})) for path in paths]
        return {path: self.wait(one).get("result", {}).get("errors") for path, one in asked}

    def end(self):
        """Lets the server write its cache, and ends it."""
        cache, end, quiet = os.path.join(self.state, ".analysis-driver"), f"-temp-{self.process.pid}", 0
        for _ in range(3000):
            self.do("server.getVersion")
            names = os.listdir(cache) if os.path.isdir(cache) else []
            quiet = 0 if any(name.endswith(end) for name in names) else quiet + 1
            if quiet == 20:
                break
        self.do("server.shutdown")
        try:
            self.process.wait(timeout=3)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.process.stdin.close()
        self.process.stdout.close()


def codes(errors):
    return None if errors is None else sorted(f"{one['location']['startLine']}:{one['code']}" for one in errors)
