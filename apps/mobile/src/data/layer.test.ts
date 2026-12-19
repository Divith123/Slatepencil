import { beforeEach, describe, expect, test } from "vitest";

import { DATABASE_NAME } from "./db/open";
import { createDataLayer, type DataLayer } from "./layer";
import { EncryptionUnavailableError } from "./errors";
import { fakeCrypto, FakeFactory, FakeFiles, FakeKeys, reply, TestClock } from "./testing/fakes";

let layer: DataLayer;
let factory: FakeFactory;
let keys: FakeKeys;
let files: FakeFiles;

const fakeApi =
  (calls: string[]) =>
  async (path: string): Promise<Response> => {
    calls.push(path);
    return path.startsWith("/v1/sync/bootstrap")
      ? reply(200, {
          view: "notices",
          items: [
            { resourceType: "notice", resourceId: "n1", revision: 1, payload: { title: "T" } },
          ],
          hasMore: false,
          cursor: "c",
        })
      : reply(404, {});
  };

beforeEach(() => {
  factory = new FakeFactory({ cipher: true });
  keys = new FakeKeys();
  files = new FakeFiles();
  layer = createDataLayer({ factory, keys, crypto: fakeCrypto, files, clock: new TestClock() });
});

describe("the data layer", () => {
  test("is closed until opened, and a build without SQLCipher cannot open it", async () => {
    expect(layer.isDatabaseOpen()).toBe(false);
    await expect(
      layer.enqueueOperation({
        kind: "attendance.mark.batch.v1",
        institutionId: "w",
        resourceId: "r",
        payload: {},
      }),
    ).rejects.toBeInstanceOf(EncryptionUnavailableError);
    const plain = createDataLayer({
      factory: new FakeFactory({ cipher: false }),
      keys: new FakeKeys(),
      crypto: fakeCrypto,
      files,
      clock: new TestClock(),
    });
    await expect(plain.openEncryptedDatabase()).rejects.toBeInstanceOf(EncryptionUnavailableError);
    expect(plain.isDatabaseOpen()).toBe(false);
  });

  test("syncs and serves cached records, and joins a sync already running", async () => {
    await layer.openEncryptedDatabase();
    const calls: string[] = [];
    await layer.setSyncSession({
      subjectId: "u1",
      workspaceId: "w1",
      fetchJson: fakeApi(calls),
      views: ["notices"],
    });
    const [a, b] = await Promise.all([layer.syncNow("manual"), layer.syncNow("foreground")]);
    expect(a).toBe(b);
    expect(calls).toHaveLength(1);
    const notices = await layer.readCached<{ title: string }>("notice", "notices");
    expect(notices[0]?.payload.title).toBe("T");
    expect(await layer.lastSyncedAt()).not.toBeNull();
  });

  test("without a session nothing is sent", async () => {
    await layer.openEncryptedDatabase();
    expect((await layer.syncNow("manual")).blocked).toBe("auth");
  });

  test("tells watchers about the queue", async () => {
    await layer.openEncryptedDatabase();
    const seen: number[] = [];
    const stop = layer.observeOperations((ops) => seen.push(ops.length));
    await layer.enqueueOperation({
      kind: "attendance.mark.batch.v1",
      institutionId: "w",
      resourceId: "r",
      payload: {},
    });
    stop();
    expect(seen.at(-1)).toBe(1);
  });

  test("another person signing in finds nothing of the last one's", async () => {
    await layer.openEncryptedDatabase();
    await layer.setSyncSession({
      subjectId: "u1",
      workspaceId: "w1",
      fetchJson: fakeApi([]),
      views: ["notices"],
    });
    await layer.syncNow("manual");
    await layer.enqueueOperation({
      kind: "attendance.mark.batch.v1",
      institutionId: "w1",
      resourceId: "r",
      payload: {},
    });
    await layer.setSyncSession({
      subjectId: "u2",
      workspaceId: "w1",
      fetchJson: fakeApi([]),
      views: ["notices"],
    });
    expect(await layer.readCached("notice")).toHaveLength(0);
    let stop = () => {};
    const pending = await new Promise<number>((resolve) => {
      stop = layer.observeOperations((ops) => resolve(ops.length));
    });
    stop();
    expect(pending).toBe(0);
  });

  test("purging removes the file, the key and the waiting attachments", async () => {
    await layer.openEncryptedDatabase();
    await layer.purgeAllLocalData();
    expect(layer.isDatabaseOpen()).toBe(false);
    expect(factory.files.has(DATABASE_NAME)).toBe(false);
    expect(keys.current).toBeNull();
    expect(files.all).toBe(true);
  });
});
