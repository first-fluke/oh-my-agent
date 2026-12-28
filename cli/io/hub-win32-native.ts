import { win32 } from "node:path";

// Only the Windows client needs these bindings. Resolve them at first use,
// never through a shell, a checkout, PATH, or an environment-supplied DLL.
function loadSecurityApi() {
  if (process.platform !== "win32" || !["x64", "arm64"].includes(process.arch))
    throw new Error("Unsupported Windows runtime");
  const ffi = process.getBuiltinModule("node:ffi") as
    | typeof import("node:ffi")
    | undefined;
  if (!ffi) throw new Error("Windows hub access requires Node FFI");
  // kernel32 is already loaded in every Windows Node process.
  const kernel = ffi.dlopen("kernel32.dll", {
    GetSystemDirectoryW: { arguments: ["pointer", "u32"], return: "u32" },
    GetCurrentProcess: { return: "u64" },
    CloseHandle: { arguments: ["u64"], return: "i32" },
    GetDriveTypeW: { arguments: ["pointer"], return: "u32" },
    GetFileAttributesW: { arguments: ["pointer"], return: "u32" },
  });
  const system = Buffer.alloc(1024);
  const length = kernel.functions.GetSystemDirectoryW(
    system,
    system.length / 2,
  );
  if (!length || length >= system.length / 2)
    throw new Error("No system directory");
  const directory = system.toString("utf16le", 0, 2 * length);
  if (!/^[A-Za-z]:\\/.test(directory))
    throw new Error("Invalid system directory");
  const security = ffi.dlopen(win32.join(directory, "advapi32.dll"), {
    OpenProcessToken: { arguments: ["u64", "u32", "pointer"], return: "i32" },
    GetTokenInformation: {
      arguments: ["u64", "u32", "pointer", "u32", "pointer"],
      return: "i32",
    },
    GetFileSecurityW: {
      arguments: ["pointer", "u32", "pointer", "u32", "pointer"],
      return: "i32",
    },
    GetSecurityDescriptorLength: { arguments: ["pointer"], return: "u32" },
  });
  const wide = (path: string) => Buffer.from(`${path}\0`, "utf16le");
  const token = Buffer.alloc(8);
  if (
    !security.functions.OpenProcessToken(
      kernel.functions.GetCurrentProcess(),
      8,
      token,
    )
  )
    throw new Error("Cannot query Windows process token");
  const handle = token.readBigUInt64LE();
  const user = Buffer.alloc(256);
  const size = Buffer.alloc(4);
  try {
    if (
      !security.functions.GetTokenInformation(
        handle,
        1,
        user,
        user.length,
        size,
      )
    )
      throw new Error("Cannot query token user");
  } finally {
    kernel.functions.CloseHandle(handle);
  }
  // TOKEN_USER starts with a SID pointer into the returned buffer. Convert it
  // to a checked offset. Never dereference a native address from JavaScript.
  const offset = Number(user.readBigUInt64LE() - ffi.getRawPointer(user));
  if (
    offset < 16 ||
    offset >= size.readUInt32LE() ||
    size.readUInt32LE() > user.length
  )
    throw new Error("Invalid token user");
  const account = user.subarray(offset, size.readUInt32LE());
  return {
    account,
    fixedDrive: (root: string) =>
      kernel.functions.GetDriveTypeW(wide(root)) === 3,
    attributes: (path: string) =>
      kernel.functions.GetFileAttributesW(wide(path)),
    descriptor(path: string) {
      const data = Buffer.alloc(8192);
      // OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION. Larger
      // descriptors and any failed read are outside this client's policy.
      if (
        !security.functions.GetFileSecurityW(
          wide(path),
          5,
          data,
          data.length,
          Buffer.alloc(4),
        )
      )
        throw new Error("Cannot inspect Windows hub permissions");
      const bytes = security.functions.GetSecurityDescriptorLength(data);
      if (bytes < 20 || bytes > data.length)
        throw new Error("Invalid security descriptor");
      return data.subarray(0, bytes);
    },
  };
}

let native: ReturnType<typeof loadSecurityApi> | undefined;
export function windowsSecurityApi() {
  native ??= loadSecurityApi();
  return native;
}
