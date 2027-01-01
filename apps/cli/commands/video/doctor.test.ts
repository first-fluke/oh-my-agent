import { describe, expect, it } from "vitest";
import {
  describeToolchain,
  findHyperframesSkills,
} from "./internal/hyperframes-workspace.js";
import { getMptProjectStatus } from "./internal/mpt-project.js";
import {
  checkHyperframesSkills,
  checkHyperframesToolchain,
  checkMptProject,
  checkNode,
  checkPretendardFont,
} from "./internal/readiness.js";

// The subprocess/network checks (ffmpeg, voicebox, oma-image, cap) are exercised
// end-to-end by the doctor command; here we cover the pure/synchronous checks.
describe("video readiness checks (pure)", () => {
  it("reports Node as present with the runtime version", () => {
    const node = checkNode();
    expect(node.name).toBe("node");
    expect(node.ok).toBe(true);
    expect(node.detail).toBe(process.version);
  });

  it("reports the hyperframes toolchain cache consistently", () => {
    // ok = a cached toolchain with its Chrome Headless Shell; anything else
    // must point at `doctor --install`. Reads the cache only — no network.
    const tc = describeToolchain();
    const check = checkHyperframesToolchain();
    expect(check.name).toBe("hyperframes-toolchain");
    const ready = Boolean(tc.version) && tc.browserReady;
    expect(check).toMatchObject(
      ready
        ? {
            ok: true,
            detail: expect.stringContaining(`hyperframes ${tc.version}`),
          }
        : { ok: false, remediation: expect.stringContaining("--install") },
    );
  });

  it("reports heygen-com/hyperframes cache state without network", () => {
    // Installed skills are listed by name and install location
    // (`home:~/.agents/skills`, ...), never by the upstream repo name.
    const found = findHyperframesSkills();
    const check = checkHyperframesSkills();
    expect(check.name).toBe("hyperframes-skills");
    const listed = Object.keys(found.skills).map(
      (name) => `${name} (${found.sources[name]})`,
    );
    expect(check).toMatchObject(
      found.missing.length === 0
        ? { ok: true, detail: expect.stringContaining(listed.join(", ")) }
        : { ok: false, remediation: expect.stringContaining("--install") },
    );
  });

  it("reports the pretendard font status consistently", () => {
    const tc = describeToolchain();
    const check = checkPretendardFont();
    expect(check.name).toBe("pretendard-font");
    // Without a cached toolchain there is no font either; both cases point
    // at `doctor --install`.
    const fontReady = Boolean(tc.version) && tc.fontReady;
    expect(check).toMatchObject(
      fontReady
        ? { ok: true, detail: expect.stringContaining("embedded") }
        : { ok: false, remediation: expect.stringContaining("--install") },
    );
  });

  it("reports the mpt project readiness consistently", () => {
    // ok reflects the cloned checkout AND its venv being installed (the real MPT
    // branch needs both). A not-ready case must carry the --install-mpt
    // remediation. The checkout lives OUTSIDE the repo, so this is env-gated.
    const status = getMptProjectStatus();
    const check = checkMptProject();
    expect(check.name).toBe("mpt-project");
    expect(check).toMatchObject(
      status.installed
        ? { ok: true, detail: expect.stringContaining("ready") }
        : { ok: false, remediation: expect.stringContaining("--install-mpt") },
    );
  });
});
