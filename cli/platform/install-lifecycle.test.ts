import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setUpOmaCode } from "./install-lifecycle.js";

const { installOmaCode } = vi.hoisted(() => ({ installOmaCode: vi.fn() }));
vi.mock("../io/oma-code-install.js", () => ({ installOmaCode }));

describe("setUpOmaCode", () => {
  beforeEach(() => {
    vi.stubEnv("OMA_CODE_BIN", "");
    installOmaCode.mockReset();
  });
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("installs the program and passes on what it does", async () => {
    const onProgress = vi.fn();
    expect(await setUpOmaCode(onProgress)).toEqual({ ready: true, notes: [] });
    expect(installOmaCode).toHaveBeenCalledWith(onProgress);
  });

  it("says why there is no program and what that means", async () => {
    installOmaCode.mockRejectedValue(new Error("There is none."));
    expect(await setUpOmaCode(() => {})).toEqual({
      ready: false,
      notes: [
        "There is none.",
        "Without oma-code, agents use their own search.",
      ],
    });
  });

  it("fetches nothing when the user has a program of their own", async () => {
    vi.stubEnv("OMA_CODE_BIN", process.execPath);
    expect(await setUpOmaCode(() => {})).toEqual({ ready: true, notes: [] });

    vi.stubEnv("OMA_CODE_BIN", "/nowhere/oma-code");
    expect(await setUpOmaCode(() => {})).toMatchObject({
      ready: false,
      notes: [
        "OMA_CODE_BIN names /nowhere/oma-code, which does not exist.",
        expect.any(String),
      ],
    });
    expect(installOmaCode).not.toHaveBeenCalled();
  });
});
