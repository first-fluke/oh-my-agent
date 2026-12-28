import { win32 } from "node:path";
import { windowsSecurityApi } from "./hub-win32-native.js";

type Access = "profile" | "profile-file" | "root" | "directory" | "file";
const system = "010100000000000512000000"; // S-1-5-18
const administrators = "01020000000000052000000020020000"; // S-1-5-32-544
const inherit = 0x03; // OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE
const fullControl = 0x1f01ff;

function requireAccess(ok: boolean): asserts ok {
  if (!ok) throw new Error("Unverifiable Windows hub access");
}

function sid(bytes: Buffer, offset: number) {
  requireAccess(offset >= 0 && offset + 8 <= bytes.length);
  const count = bytes.readUInt8(offset + 1);
  const end = offset + 8 + 4 * count;
  requireAccess(
    bytes.readUInt8(offset) === 1 &&
      count > 0 &&
      count <= 15 &&
      end <= bytes.length,
  );
  return { id: bytes.toString("hex", offset, end), end };
}

// GetFileSecurityW returns a self-relative SECURITY_DESCRIPTOR. Accept
// ordinary allow ACEs only. Null DACLs, conditional/object ACEs, truncated
// SIDs and ambiguous inheritance fail closed, independent of OS language.
function checkDescriptor(data: Buffer, account: string, access: Access) {
  requireAccess(data.length >= 20);
  const control = data.readUInt16LE(2);
  requireAccess(data[0] === 1 && (control & 0x8004) === 0x8004);
  if (access === "root") requireAccess((control & 0x1000) !== 0); // SE_DACL_PROTECTED
  const owner = data.readUInt32LE(4);
  const acl = data.readUInt32LE(16);
  requireAccess(
    owner >= 20 &&
      acl >= 20 &&
      acl + 8 <= data.length &&
      owner % 4 === 0 &&
      acl % 4 === 0,
  );
  const ownerSid = sid(data, owner);
  const profile = access === "profile" || access === "profile-file";
  requireAccess(
    ownerSid.id === account ||
      (access === "profile" && [system, administrators].includes(ownerSid.id)),
  );
  const end = acl + data.readUInt16LE(acl + 2);
  requireAccess(
    (data[acl] === 2 || data[acl] === 4) &&
      end >= acl + 8 &&
      end <= data.length &&
      (end <= owner || acl >= ownerSid.end),
  );
  const count = data.readUInt16LE(acl + 4);
  let offset = acl + 8;
  let usable = false;
  for (let n = 0; n < count; n++) {
    requireAccess(offset + 8 <= end);
    const flags = data.readUInt8(offset + 1);
    const size = data.readUInt16LE(offset + 2);
    requireAccess(
      data[offset] === 0 && (flags & ~0x13) === 0 && offset + size <= end,
    );
    const mask = data.readUInt32LE(offset + 4);
    const trustee = sid(data, offset + 8);
    requireAccess(trustee.end === offset + size);
    if (trustee.id === account) {
      if (
        mask === fullControl &&
        (profile || access === "file" || (flags & inherit) === inherit)
      )
        usable = true;
    } else {
      // Existing Windows profile folders can grant SYSTEM and Administrators
      // full access and others read/execute. Hub objects are user-only.
      requireAccess(
        profile &&
          ([system, administrators].includes(trustee.id) ||
            (mask & ~0x1200a9) === 0),
      );
    }
    offset += size;
  }
  requireAccess(usable);
}

/** Check every component before following it. No UNC, ADS, mapped drives,
 * junctions, symlinks, cloud placeholders or alternate profile trees. */
export function checkWindowsHubPath(
  home: string,
  path: string,
  access: Access,
) {
  requireAccess(
    /^[a-z]:\\/i.test(home) &&
      path.startsWith(`${home}\\`) &&
      win32.normalize(path) === path &&
      !/[:\0]/.test(path.slice(2)),
  );
  const api = windowsSecurityApi();
  const root = win32.parse(home).root;
  requireAccess(api.fixedDrive(root));
  const account = sid(api.account, 0).id;
  let current = root;
  for (const name of path.slice(root.length).split("\\")) {
    requireAccess(!!name && !/[. ]$/.test(name));
    current = win32.join(current, name);
    const attributes = api.attributes(current);
    const directory =
      current !== path || (access !== "file" && access !== "profile-file");
    requireAccess(
      attributes !== 0xffffffff &&
        (attributes & 0x400) === 0 &&
        !!(attributes & 0x10) === directory,
    );
    if (current === home || current.startsWith(`${home}\\`)) {
      const kind =
        current === path
          ? access
          : current === win32.join(home, ".oma-hub")
            ? "root"
            : current.startsWith(`${win32.join(home, ".oma-hub")}\\`)
              ? "directory"
              : "profile";
      checkDescriptor(api.descriptor(current), account, kind);
    }
  }
}
