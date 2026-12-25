import { track } from "./track.js";

const members = new Map();

export function getUsr(id) {
  track("getUsr", id);
  const known = members.get(id);
  if (known) return known;
  const member = { id, name: "Guest", points: 0 };
  members.set(id, member);
  return member;
}
