export class ConfigError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ConfigError";
  }
}

/** The model a role is set to is not known; `vendor` is the CLI its slug names. */
export class UnknownModelError extends ConfigError {
  readonly vendor: string | undefined;

  constructor(message: string, vendor: string | undefined) {
    super(message);
    this.vendor = vendor;
  }
}
