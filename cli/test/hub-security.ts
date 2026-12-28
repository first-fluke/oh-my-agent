// Synthetic binary TOKEN_USER SID and self-relative descriptor. The native
// tests supply these bytes instead of querying the computer's permissions.
export const accountSid = Buffer.from(
  "0102000000000005150000002a000000",
  "hex",
);
export const otherSid = Buffer.from("01020000000000051500000063000000", "hex");

export function descriptor(
  owner = accountSid,
  grants = [accountSid],
  flags = 3,
) {
  const aces = grants.map((sid) => {
    const ace = Buffer.alloc(8 + sid.length);
    ace[1] = flags;
    ace.writeUInt16LE(ace.length, 2);
    ace.writeUInt32LE(0x1f01ff, 4);
    sid.copy(ace, 8);
    return ace;
  });
  const header = Buffer.alloc(20);
  header[0] = 1;
  header.writeUInt16LE(0x9004, 2);
  header.writeUInt32LE(20, 4);
  header.writeUInt32LE(20 + owner.length, 16);
  const acl = Buffer.alloc(8);
  acl[0] = 2;
  acl.writeUInt16LE(8 + Buffer.concat(aces).length, 2);
  acl.writeUInt16LE(aces.length, 4);
  return Buffer.concat([header, owner, acl, ...aces]);
}
