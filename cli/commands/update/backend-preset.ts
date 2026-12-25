import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parse as parseYaml } from "yaml";

/**
 * Checksums of every shipped version of the presets' reference files, today's
 * included, since the preset has its current framework. A copy in `stack/`
 * with one of them was never edited. Add the new checksum when you change such
 * a file, and keep the earlier ones: projects still hold those versions.
 */
export const SHIPPED_PRESET_FILES: Readonly<
  Record<string, Readonly<Record<string, readonly string[]>>>
> = {
  node: {
    "api-template.ts": [
      "4b06a320b1af57b25234f68ad24118baee3a1d5a0deb332ba482250fb80c9229",
      "f5ccbbacbf4311dce940df6874d92d383fdc722425d6a8abc739bb4152e23d8a",
      "a40b2df62b1e76c0a87ce1d6df43b02b6f0179a81cecd23d5b64dec62f25c417",
    ],
    "snippets.md": [
      "e96a61b869072ed8139fde9ce3eabea30c546c2d73dcc23268707f2e125179f0",
      "db667c926361318d111ddc32d8313d4c0d4023a0f479d3f456ecfb9dd879f0be",
      "5cb7eed3a53f759cea17a663a90e1bb1ebd16689c0dab0d2b2bdbe8171f805bb",
      "55a8895ef4b85c1ffacbdaea8740d3d0064a523e61bbeb0d0f20d5491a68974c",
    ],
    "tech-stack.md": [
      "3f6a85bb22e46f732e581e32e083ed8d6f6dc2942d74987984b689d226f59288",
      "3efb3d844cbfed2acc1a6c683ad800aed0b7493a237c7e382b2cc939e56a39bc",
      "d323d5bf9027f8dbef26fb23f83b4ec45def3009e47f2e3680ca19355652f630",
    ],
  },
  python: {
    "api-template.py": [
      "5168919071a24a1a5ba1751137184312e149570ce370031cf5e350ecb8d57d0c",
      "1f967efefecd3f8cc83c6da893eb1f11929a1ec665677e75164c3403320bbbea",
    ],
    "snippets.md": [
      "61cbe1c450a1a1e5d3ebb4d547ce9f4d8e6a9d7e26f350ae8162c4b33e9a8b20",
      "da89a5de0c393e471de6c532cee65ba08fe6c92300d5e5fc114746b89a1ade45",
      "74606a52570be7797d930cfc8adaff5cddbcd169cec84fd877c3da897f5a79de",
      "ede246af6ee93836406122603139fe9cdb041a262c10dae650b733ffd0c6e50a",
      "062d06a02eb50c669c500137f3f74e3df8c10adbb2cf1180bcd0a39c3849a935",
    ],
    "tech-stack.md": [
      "dc86fd1a870f7065933e796848ed6ebb7111aa0f65aefe79429220817eea491c",
      "ef8b6df9b7b2223de9f16c3b7067aa851cb46efff5e7969802365620f64efb47",
    ],
  },
  rust: {
    "api-template.rs": [
      "90a032eef28031d5af902e5061796be935dd2c20e23277c3a072d7d02f6ea05b",
      "c536bf54632ae4897271d5af30dbf23c2b4f7abfd6177ea9e4f0069264888c08",
      "72c106604bf2049d4136d1ed27eeb9b12df3a97fd68b6c6abe9227ffd8d96179",
      "9db64fe1ebd94a8a50fad05187e70ba689228adf6eadfe14b5d208754dfa771d",
      "45cf8622f22ee0465dc4ded638014c0c3bf42b4a32c5df75e2dc7bc4144db828",
    ],
    "snippets.md": [
      "125f8e70a26d850575724c69ab919c28d590aa83200c4d4b83ccc9b8cac4bc09",
      "bfbfebb8dd82343040ea234ff63de7d13a21ea9ba63df56e9123748c95ab712e",
      "3dc460a8b1556ee194be5d274ab4f2484d9d71e81b1b8801277053d222cc24b9",
      "ffe936bf9a21114a932283a72215adbc56c563ecebe95f6e7800443a0dc01f7b",
      "26280969614bac39789d754896c81efad7b1929bf0c61fffb10abbfec0ceef6c",
      "63fcc0daa804e98b3ecd0d870fc454326d88a3c76a28047a0c9f9cd35741d01a",
    ],
    "tech-stack.md": [
      "b8acf3fc59bb0aa4016bf0f7da87fb1c9c5b4f9a7ea50d252c023c72b248fac3",
      "536055f68cb5c799af30c8a55fa809403fb2edd1f5d22106abc7a4131f575583",
      "dbf79001acba74a21386ab1f894454b70f51e4e7e87063c4e1fd57c03e695fab",
      "2c65e7d9d5a335c1906bfe6a5c0c355635e205ca70f4b0f616253b54decd72f4",
    ],
  },
};

/** sha256 of a text file, the same for a checkout with CRLF line endings. */
export function presetFileChecksum(path: string): string {
  return createHash("sha256")
    .update(readFileSync(path, "utf-8").replaceAll("\r\n", "\n"))
    .digest("hex");
}

interface StackIdentity {
  language?: unknown;
  framework?: unknown;
  orm?: unknown;
  source?: unknown;
}

function readManifest(dir: string): StackIdentity | null {
  try {
    const manifest: unknown = parseYaml(
      readFileSync(join(dir, "stack.yaml"), "utf-8"),
    );
    return typeof manifest === "object" ? manifest : null;
  } catch {
    return null; // Missing or broken: nothing says which preset this is.
  }
}

/**
 * Replace the reference files of a backend preset (snippets, tech stack, API
 * template) that the project never edited. An update keeps `stack/`, so they
 * would stay at the version of the first installation, with its mistakes. A
 * project on another framework than today's preset keeps its files.
 */
export function refreshBackendPreset(cwd: string, repoDir: string): void {
  const skill = join(".agents", "skills", "oma-backend");
  const stackDir = join(cwd, skill, "stack");
  const installed = readManifest(stackDir);
  if (installed?.source !== "preset") return;
  const language = String(installed.language);
  if (!Object.hasOwn(SHIPPED_PRESET_FILES, language)) return;

  const variantDir = join(repoDir, skill, "variants", language);
  const current = readManifest(variantDir);
  if (
    installed.framework !== current?.framework ||
    installed.orm !== current?.orm
  ) {
    return;
  }
  for (const [name, shipped] of Object.entries(
    SHIPPED_PRESET_FILES[language] ?? {},
  )) {
    const target = join(stackDir, name);
    const source = join(variantDir, name);
    if (!existsSync(target) || !existsSync(source)) continue;
    if (shipped.includes(presetFileChecksum(target))) {
      writeFileSync(target, readFileSync(source));
    }
  }
}
