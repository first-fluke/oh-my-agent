/**
 * Migration 042: Remove workflows that stopped shipping before migration 040.
 *
 * `oma update` overwrites shipped workflows but never prunes one that stopped
 * shipping, and none of these had a removal migration, so a project installed
 * before the removal still carries the file. Two of them (`setup.md`,
 * `exec-plan.md`) tell the reader to run `/orchestrate` or `/ralph`, which
 * migration 040 has since removed. The vendor commands linked to a removed
 * workflow are pruned by the link step once the source is gone.
 *
 * Remove only exact historical OMA workflow contents, accepting checkout
 * line-ending differences. Matching a name or description alone can delete
 * a workflow the project edited while keeping its original metadata.
 */
import { createHash } from "node:crypto";
import { lstatSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { Migration } from "./index.js";

// Full-content fingerprints from the official .agent/.agents workflow history.
// Keep unknown versions and project-specific copies rather than guessing.
const RETIRED: readonly {
  file: string;
  hashes: ReadonlySet<string>;
  replacement: string;
}[] = [
  {
    file: "setup.md",
    hashes: new Set([
      "070238f8e98e27cf06f7cbc7ba2d180c5ca8cd56d40a7d4e5c8f97ee58e1058b",
      "11ea361921c9fb74cbf573b955b3faf9f3f6f1d6f78c5d034c83121e743f3d44",
      "24b604e11db67b6da23c7bad670b51d25ac518e7ffd0027e8fdb4d60e21a12fb",
      "3109960014319ce525bd938a38f046e8c2fcc062afd4174af984aa46a399f7cf",
      "7a86f57f435ef3802beab0f362ae0778a5475ac7f4b9d6a8a5187c40384fb294",
      "7e38ec48879f235330ea082ad32792cefb684bd2db71c73fc1b33de9c4201776",
      "84f193e606e6207eb9a2e22bbdae6460d607994d5467fe9cce7c8bf34eeabb02",
      "9e14cc44ac8760cbc3b87cf53d0bb70683d06d8b1f434ca004580fc8bb89c9be",
      "c9fefd868da7bac110288abc94f9d85fb6a671d2ab9ef06c13a60a799cd8b697",
      "f3567a0cf27c6ae8f3790988834ac71fd4f208717fc6bee89d0f1ee4a95bb693",
    ]),
    replacement: "`oma install` / `oma doctor`",
  },
  {
    file: "exec-plan.md",
    hashes: new Set([
      "0bd211ec89a23cbff3fb800c80079bfd3ee6d5baa65a0a97b1137d3cba96c483",
      "38761d56f3a73433bf338fe7542181d1e65d442626a50f3845ef315d11556f25",
      "4cfd611a6c375c98e5014f42640473336dcf913b4a6940c71439ddab01ad90db",
      "7e3dd74fcbe4bc9adb568ecedc31d2295271e694762a309e4149a80a79ce91c7",
      "bc6ecc92709ebbd7ea56223d5f2773a581a016d4a10ef61424ee327d272f98a5",
      "ddb7c2dbc5a9a5fed4d59d59b7049d3a864b4719283d32b0c4579f7f158aa6e2",
      "ff90e9e0dd1e0f5469e4783f9a5b4e47dc101a6b1bc52a80a00deecf7cc2c9b5",
    ]),
    replacement: "/plan",
  },
  {
    file: "coordinate.md",
    hashes: new Set([
      "33be4f572b81edd47d336066058d7b525fcf3e59eca5f891cc75f98a60bc093d",
      "470b40f260f4e62a9ada911aec3b9bf99fc1f8dfab55fb1cf6092625cc76d4fb",
      "4d8a9b51f476cae7abb5a89f5e2e22a49a6d70c65613512605e1a85051409410",
      "4ee1607690e5cc26aa27d841da1e25d3bde906271e87c3ad24b8008036917125",
      "61ee9266815387000cac009a7fdb6729866e908f8f88368307dbf8a237634ba2",
      "6dcd547dd7d59f096c13dd9acdf08c2d1bfc30966940cc28a6d95a1b30e7175a",
      "9bce4434a9e2a1e9bfd3a469cd3bc857f7146c99f4c70f71202ffcc0854a26a4",
      "b357b5de26f3ad16d57fc80b14871b1fdcec7c7d464860741efb13b0a3c8a3cf",
      "bf2600764b7cba9503032a939fe1d944ee494ce945ce00710c875eb009c39f3b",
      "bffeee6891c2793e5f49bc13de4d03de2ab024f2faeb09e67e3378568fda88b3",
      "e4c860493905717e45266cf5a8b7cf01e9625823d30e72e9afa42a7ed440766d",
      "f865fff71294753d5e01efad1d0fecbc8f1ae87d8baadf50f8d1a12f23458eef",
      "fb2b72566c2abd91efa5e1c6eeb10577092c6554e6b34dda864186c6d9d4da25",
    ]),
    replacement: "/work",
  },
  {
    file: "coordinate-pro.md",
    hashes: new Set([
      "20bcb1efa64ba060c5b7f363eaede49966f3eef24381124afbf20ae51e655094",
      "338032f1613d3c8aa30f87ae61391e0f3785b5fe448a9e5e01b1677278a2798d",
      "6cbd28195f9c118bc5c2e4328828112d6b751b361a95d6a936dbc13f10efd24c",
      "9a34b734ce7cf82d39f05e4a28e9a55139eaa0bde8ee1438fdeb67cc0c7a2c87",
      "a6aa1c9485d5e9918419fea6fd4b9a716d3238dd53fdcb0fd7df471a02281958",
      "a7dbceb54efe8bc041556fdb1d4141bbdc89d2a809e1d2589aa3413f47dac9db",
    ]),
    replacement: "/ultrawork",
  },
  {
    file: "pdf.md",
    hashes: new Set([
      "6d48572c81fa41f52360a5c3c6ed6da95d45cac1ea4e19ca11af3897c248aa5e",
      "af3d2cd44b310b4f4cb8cb4f9d6378b608f4452a75e928c8c4339d5d6147a8c9",
      "b78a13ad0db3290387fc3b63ded14a3beab380f52fbeb4ffe46e2306ac2d7950",
      "e76dbb82648890420a2f83341551ab59fdc86b217e9e614da82b6d05fc075aa5",
      "ecea1d9141d7fc51c3cd7f82f6ab11f1bd4515f952a3ea0011a71e1d69555543",
    ]),
    replacement: "/convert",
  },
  {
    file: "deepsec.md",
    hashes: new Set([
      "0dda5c95b515da7147c16cf230dd13163e5e5c997016f11fa8f09fb0da4df8c7",
      "3277ccf28d0c65c7732f5ff6c6fe24c05d49f9be4d659dd3f560e2b74bffa873",
      "4d7cd6b002dc5c33c811fcdd40f2ed5549b5f4bff758d2b2998f1b911c87ba00",
      "6f74bc401ebdc82d543aaa442238f0f496a8c534f11b4800973e8dfcb4414c16",
      "79e4ee158f5fe71ca0e37a238f085be0044d05f24edd8ed87178db24035f0f91",
      "7c680af8ebe436234e176e415cc7961b7d7958ad4db390aa645f3fc6acdad6a4",
      "838d5fb63b6de2a7a5c6d420662c7a732adb09fee77298ce49e9ea777425da19",
      "93f3c82a1a20634c8b9ff272272547fdf5a5dac7c77fc9e15f5565ae30b0caf5",
      "a0f3e75691edbfa50596e812df57b99ab6b71e4eff2f54af8e567e666d65d530",
      "ef3d59e6bfd0a8c93223e2fe8993d125818dc0a043ed9ca843bb7f076dfff119",
      "f12b2bc59e4d9f29aae05af2a77556b2ae1d170bb0ba245bbb7d5fe944390bf8",
      "f3e8292e3a12ebd0d1217dbf21ba2b685bbd21976dbac0cbf3a6c03820c0c632",
    ]),
    replacement: "/security",
  },
];

export const migrateRemoveRetiredWorkflows: Migration = {
  name: "042-remove-retired-workflows",
  up(cwd: string): string[] {
    const actions: string[] = [];
    for (const { file, hashes, replacement } of RETIRED) {
      const workflowPath = join(cwd, ".agents", "workflows", file);
      try {
        if (!lstatSync(workflowPath).isFile()) continue;
        const content = readFileSync(workflowPath, "utf-8").replace(
          /\r\n/g,
          "\n",
        );
        if (!hashes.has(createHash("sha256").update(content).digest("hex")))
          continue;
        rmSync(workflowPath, { force: true });
        actions.push(
          `workflows/${file} (removed retired workflow; use ${replacement})`,
        );
      } catch {
        // Best-effort: leave an unreadable or protected file untouched.
      }
    }
    return actions;
  },
};
