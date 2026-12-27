import { Command } from "commander";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  registerDefaultInstallAction,
  registerInstall,
  resolveInstallYesFlag,
} from "./command.js";

const installMock = vi.hoisted(() => vi.fn(async () => {}));

vi.mock("./run.js", async (importOriginal) => {
  const actual = await importOriginal<typeof import("./run.js")>();
  return { ...actual, install: installMock };
});

function makeProgram(options: { exitOverride?: boolean } = {}): Command {
  // Subcommands copy exit and output settings when they are registered. Set
  // them first so a parse error reaches the test as a CommanderError instead
  // of calling process.exit.
  const program = new Command();
  if (options.exitOverride)
    program.exitOverride().configureOutput({ writeErr: () => {} });
  registerDefaultInstallAction(program);
  registerInstall(program);
  return program;
}

describe("install command options", () => {
  beforeEach(() => {
    installMock.mockClear();
  });

  it("resolveInstallYesFlag reads root program opts", () => {
    const program = new Command();
    program.option("-y, --yes");
    program.parse(["node", "oma", "--yes"]);
    expect(resolveInstallYesFlag(program)).toBe(true);
    expect(resolveInstallYesFlag(program, {})).toBe(true);
  });

  it("oma install --yes passes yes: true to install()", async () => {
    await makeProgram().parseAsync(["node", "oma", "install", "--yes"]);
    expect(installMock).toHaveBeenCalledWith({ yes: true });
  });

  it("oma --yes install passes yes: true to install()", async () => {
    await makeProgram().parseAsync(["node", "oma", "--yes", "install"]);
    expect(installMock).toHaveBeenCalledWith({ yes: true });
  });

  it("oma install without --yes passes yes: false to install()", async () => {
    await makeProgram().parseAsync(["node", "oma", "install"]);
    expect(installMock).toHaveBeenCalledWith({ yes: false });
  });

  it("passes the explicit Bot target, preset and library without project defaults", async () => {
    await makeProgram().parseAsync([
      "node",
      "oma",
      "install",
      "--target",
      "grok-bot",
      "--preset",
      "research",
      "--workflows-dir",
      "/tmp/bot workflows",
    ]);
    expect(installMock).toHaveBeenCalledWith({
      yes: false,
      target: "grok-bot",
      preset: "research",
      workflowsDir: "/tmp/bot workflows",
    });
  });

  it("rejects a mistyped Bot target before installation", async () => {
    const program = makeProgram({ exitOverride: true });
    await expect(
      program.parseAsync(["node", "oma", "install", "--target", "grokbot"]),
    ).rejects.toThrow(
      expect.objectContaining({
        code: "commander.invalidArgument",
        message: expect.stringContaining("argument 'grokbot' is invalid"),
      }),
    );
    expect(installMock).not.toHaveBeenCalled();
  });

  it.each([false, true])(
    "passes an explicit frontend preset with yes=%s",
    async (yes) => {
      await makeProgram().parseAsync([
        "node",
        "oma",
        "install",
        "--preset",
        "frontend",
        ...(yes ? ["--yes"] : []),
      ]);
      expect(installMock).toHaveBeenCalledWith({ yes, preset: "frontend" });
    },
  );

  it("documents preset choices and non-interactive defaults in install help", () => {
    const installCommand = makeProgram().commands.find(
      (command) => command.name() === "install",
    );
    const help = installCommand?.helpInformation();
    expect(help).toContain("--preset <name>");
    expect(help).toContain('"frontend"');
    expect(help).toContain('"all"');
    expect(help).toContain("default: all with --yes/CI");
  });

  it.each(["unknown-preset", "custom", "__proto__"])(
    "rejects preset %s before installation",
    async (preset) => {
      const program = makeProgram({ exitOverride: true });
      await expect(
        program.parseAsync([
          "node",
          "oma",
          "install",
          "--yes",
          "--preset",
          preset,
        ]),
      ).rejects.toThrow(
        expect.objectContaining({
          code: "commander.invalidArgument",
          message: expect.stringContaining(`argument '${preset}' is invalid`),
        }),
      );
      expect(installMock).not.toHaveBeenCalled();
    },
  );

  it("oma --yes passes yes: true to install()", async () => {
    await makeProgram().parseAsync(["node", "oma", "--yes"]);
    expect(installMock).toHaveBeenCalledWith({ yes: true });
  });

  it("passes provider and Honcho connection flags to install", async () => {
    await makeProgram().parseAsync([
      "node",
      "oma",
      "install",
      "--yes",
      "--code-intelligence",
      "gortex",
      "--semantic-memory",
      "honcho",
      "--honcho-url",
      "http://127.0.0.1:8000",
      "--honcho-workspace",
      "team",
    ]);
    expect(installMock).toHaveBeenCalledWith({
      yes: true,
      codeIntelligence: "gortex",
      semanticMemory: "honcho",
      honchoUrl: "http://127.0.0.1:8000",
      honchoWorkspace: "team",
    });
  });

  it("rejects unsupported provider names before installation", async () => {
    const program = makeProgram({ exitOverride: true });
    await expect(
      program.parseAsync([
        "node",
        "oma",
        "install",
        "--code-intelligence",
        "invalid",
      ]),
    ).rejects.toThrow(
      expect.objectContaining({
        code: "commander.invalidArgument",
        message: expect.stringContaining("argument 'invalid' is invalid"),
      }),
    );
    expect(installMock).not.toHaveBeenCalled();
  });

  it("passes Serena alongside a role preset and explains separate installation", async () => {
    const program = makeProgram();
    await program.parseAsync([
      "node",
      "oma",
      "install",
      "--yes",
      "--preset",
      "engineer",
      "--code-intelligence",
      "serena",
    ]);
    expect(installMock).toHaveBeenCalledWith({
      yes: true,
      preset: "engineer",
      codeIntelligence: "serena",
    });
    const help = program.commands
      .find((command) => command.name() === "install")
      ?.helpInformation();
    expect(help?.replace(/\s+/g, " ")).toContain(
      "Install Serena or Gortex (experimental) separately on PATH.",
    );
  });

  it.each(["brave", "exa"])(
    "passes %s web selection to the installer",
    async (webSearch) => {
      await makeProgram().parseAsync([
        "node",
        "oma",
        "install",
        "--yes",
        "--web-search",
        webSearch,
      ]);
      expect(installMock).toHaveBeenCalledWith({ yes: true, webSearch });
    },
  );

  it("rejects unregistered web providers before installation", async () => {
    const program = makeProgram({ exitOverride: true });
    await expect(
      program.parseAsync([
        "node",
        "oma",
        "install",
        "--yes",
        "--web-search",
        "unregistered-provider",
      ]),
    ).rejects.toThrow(
      expect.objectContaining({
        code: "commander.invalidArgument",
        message: expect.stringContaining(
          "argument 'unregistered-provider' is invalid",
        ),
      }),
    );
    expect(installMock).not.toHaveBeenCalled();
  });
});
