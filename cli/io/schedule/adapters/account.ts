import { foreignHomeReason } from "../../../utils/account-home.js";

/** Refuse to register or remove a job from a home that is not the account's. */
export function assertAccountHome(): void {
  const reason = foreignHomeReason();
  if (reason) throw new Error(`The scheduler was not changed: ${reason}.`);
}
