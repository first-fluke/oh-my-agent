import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  agentMemoryServicePath,
  renderLaunchdService,
  renderSystemdService,
} from "../../platform/agentmemory/service-files.js";
import type { MemoryServiceCommand } from "../../types/memory.js";
import { repairLoginService } from "./049-login-service-restart.js";

let homeDir: string;
beforeEach(() => {
  homeDir = mkdtempSync(join(tmpdir(), "oma-migrate-049-"));
});
afterEach(() => rmSync(homeDir, { recursive: true, force: true }));

/** The file as earlier versions wrote it, and as this one writes it. */
function files(platform: "darwin" | "linux") {
  const spec = { homeDir, port: 3456, executable: "/x/agentmemory" };
  const current =
    platform === "darwin"
      ? renderLaunchdService(spec)
      : renderSystemdService(spec);
  const previous =
    platform === "darwin"
      ? current.replace(
          /<key>KeepAlive<\/key>[\s\S]*?<integer>60<\/integer>/,
          "<key>KeepAlive</key>\n  <true/>",
        )
      : current.replace(
          "RestartSec=60\nRemainAfterExit=yes\n",
          "RestartSec=2\n",
        );
  const path = agentMemoryServicePath(homeDir, platform) ?? "";
  mkdirSync(dirname(path), { recursive: true });
  return { path, current, previous };
}

function scheduler(failing: string[] = []) {
  const ran: string[] = [];
  const run = ({ bin, args }: MemoryServiceCommand) => {
    ran.push([bin, ...args].join(" "));
    return { status: failing.includes(args[0] ?? "") ? 1 : 0 };
  };
  return { ran, run };
}

const verbs = (ran: string[]) => ran.map((line) => line.split(" ")[1]);

describe("049 login service restart", () => {
  it("changes a loaded launchd job once and loads it again", () => {
    const { path, current, previous } = files("darwin");
    expect(previous).not.toBe(current);
    writeFileSync(path, previous);
    const { ran, run } = scheduler();
    const repair = () =>
      repairLoginService({ homeDir, platform: "darwin", run });

    expect(repair()).toHaveLength(1);
    expect(readFileSync(path, "utf8")).toBe(current);
    expect(verbs(ran)).toEqual(["print", "bootout", "bootstrap"]);

    expect(repair()).toEqual([]);
    expect(ran).toHaveLength(3);
  });

  it("leaves a job unloaded that was not loaded", () => {
    const { path, current, previous } = files("darwin");
    writeFileSync(path, previous);
    const { ran, run } = scheduler(["print"]);

    repairLoginService({ homeDir, platform: "darwin", run });

    expect(readFileSync(path, "utf8")).toBe(current);
    expect(verbs(ran)).toEqual(["print"]);
  });

  it("changes a systemd unit and only reloads the manager", () => {
    const { path, current, previous } = files("linux");
    expect(previous).not.toBe(current);
    writeFileSync(path, previous);
    const { ran, run } = scheduler();
    const repair = () =>
      repairLoginService({ homeDir, platform: "linux", run });

    expect(repair()).toHaveLength(1);
    expect(readFileSync(path, "utf8")).toBe(current);
    expect(ran).toEqual(["systemctl --user daemon-reload"]);
    expect(repair()).toEqual([]);
  });

  it("does nothing without the service or with another file in its place", () => {
    const { ran, run } = scheduler();
    expect(repairLoginService({ homeDir, platform: "darwin", run })).toEqual(
      [],
    );

    const { path, previous } = files("darwin");
    const other = previous.replace("dev.oma.agentmemory", "com.example.own");
    writeFileSync(path, other);

    expect(repairLoginService({ homeDir, platform: "darwin", run })).toEqual(
      [],
    );
    expect(readFileSync(path, "utf8")).toBe(other);
    expect(ran).toEqual([]);
  });
});
