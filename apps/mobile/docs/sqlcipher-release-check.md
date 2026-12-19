# SQLCipher release check

`expo-sqlite` only encrypts when the native binary was built with SQLCipher
(`["expo-sqlite", { "useSQLCipher": true }]` in `app.json`, then `expo prebuild`). It is not available in
Expo Go, and `PRAGMA key` is silently ignored by a binary without it. The app therefore fails closed:
`openEncryptedDatabase()` throws `EncryptionUnavailableError` unless `PRAGMA cipher_version` returns a row.

A development build is not evidence for a release. For every release candidate, on a **signed** iOS
build and a **signed** Android build on physical devices, record:

1. The build id, the OS and device, and the commit.
2. The app starts and shows data after sign-in (so `PRAGMA cipher_version` returned a row). Then force a
   build without SQLCipher in a debug variant and confirm the app shows "secure storage unavailable"
   and reads or creates no table.
3. Pull the database file off the device (`slatepencil-private.db` in the app's SQLite directory) and run
   `file` and `strings` on it: it must not be recognised as an SQLite 3 database, and no table or column
   name from `src/data/db/schema.ts` and no institution or student text may appear.
4. Open the file with the wrong key: reads must fail ("file is not a database").
5. Restore the device backup on a fresh install without the Keychain/Keystore entry: the file must be
   unreadable and the app must ask the person to sign in again.
6. Rotate the key (`rotateKey`), kill the app between the staged and the promoted step, relaunch: the
   database must open and the staged key must be promoted.
7. Inspect media, thumbnails, notification text and crash logs for plaintext child data. Attachments waiting
   to upload live under the app's private directory protected by the OS, not by SQLCipher.

Outcome per item: PASS / FAIL / BLOCKED / NOT RUN, with the evidence (screenshot or command output) and the
reviewer. Any FAIL of 2 or 3 blocks the release.

Status of this repository: items 1 to 7 are NOT RUN. The code paths they exercise are covered by unit tests
against a fake database (`pnpm --filter mobile run test`), which is not evidence of encryption.
