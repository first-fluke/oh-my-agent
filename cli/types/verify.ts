export interface VerifyCheck {
  name: string;
  status: "pass" | "fail" | "warn" | "skip";
  message?: string;
  /** One line per finding when the message alone cannot carry them. */
  details?: string[];
}

export interface VerifyResult {
  ok: boolean;
  agent: string;
  workspace: string;
  checks: VerifyCheck[];
  summary: {
    passed: number;
    failed: number;
    warned: number;
  };
}
