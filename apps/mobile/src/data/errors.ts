/** The build has no SQLCipher, so a key would be ignored and the file would hold plain text. The app
 *  refuses to continue rather than store protected records unencrypted. */
export class EncryptionUnavailableError extends Error {
  constructor(message = "Encrypted storage is not available in this build.") {
    super(message);
    this.name = "EncryptionUnavailableError";
  }
}

/** The database was written by a build this one cannot read safely. Nothing is dropped. */
export class SchemaMismatchError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "SchemaMismatchError";
  }
}

/** An operation the offline policy never allows to be queued on a device. */
export class OfflineNotAllowedError extends Error {
  constructor(kind: string) {
    super(`"${kind}" cannot be done offline.`);
    this.name = "OfflineNotAllowedError";
  }
}

/** A state change the operation lifecycle does not permit. */
export class IllegalTransitionError extends Error {
  constructor(from: string, to: string) {
    super(`An operation cannot go from ${from} to ${to}.`);
    this.name = "IllegalTransitionError";
  }
}
