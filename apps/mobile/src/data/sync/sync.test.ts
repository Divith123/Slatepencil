import { beforeEach, describe, expect, test } from "vitest";

import { migrate } from "../db/schema";
import { enqueue, load } from "../outbox/outbox";
import type { Db } from "../ports";
import { runSync, type SyncDeps, type SyncSession } from "./engine";
import { fakeCrypto, FakeFactory, FakeFiles, reply, TestClock } from "../testing/fakes";

/** A server the engine can talk to: it holds views and receipts and answers the sync paths. */
class FakeServer {
  views: Record<
    string,
    { items: { resourceType: string; resourceId: string; revision: number; payload: unknown }[] }
  > = {};
  log: {
    view: string;
    seq: number;
    resourceType: string;
    resourceId: string;
    revision: number;
    change: string;
    payload?: unknown;
  }[] = [];
  receipts = new Map<string, { outcome: string; detail: unknown; serverRevision: number | null }>();
  applied: string[] = [];
  down = false;
  loseAnswers = false;
  signedOut = false;
  epoch = "a";
  requests: string[] = [];

  handle = async (path: string, init?: RequestInit): Promise<Response> => {
    this.requests.push(`${init?.method ?? "GET"} ${path}`);
    if (this.down) throw new TypeError("Network request failed");
    if (this.signedOut) return reply(401, { code: "unauthenticated" });
    const url = new URL(path, "http://x");
    if (url.pathname === "/v1/sync/bootstrap") {
      const view = url.searchParams.get("view") ?? "";
      const data = this.views[view];
      if (!data) return reply(403, { code: "forbidden" });
      const last = this.log.findLast((c) => c.view === view)?.seq ?? 0;
      return reply(200, {
        view,
        items: data.items,
        hasMore: false,
        cursor: `${this.epoch}:${last}`,
      });
    }
    if (url.pathname === "/v1/sync/changes") {
      const view = url.searchParams.get("view") ?? "";
      const [epoch, seq] = (url.searchParams.get("cursor") ?? "").split(":");
      if (epoch !== this.epoch) return reply(409, { code: "cursor_invalid" });
      const changes = this.log.filter((c) => c.view === view && c.seq > Number(seq));
      return reply(200, {
        view,
        changes,
        hasMore: false,
        cursor: `${this.epoch}:${changes.at(-1)?.seq ?? seq}`,
      });
    }
    if (url.pathname === "/v1/sync/operations" && init?.method === "POST") {
      const { operations } = JSON.parse(String(init.body)) as { operations: { opId: string }[] };
      const receipts = operations.map((op) => {
        const known = this.receipts.get(op.opId);
        if (!known) {
          this.applied.push(op.opId);
          this.receipts.set(op.opId, { outcome: "accepted", detail: {}, serverRevision: 1 });
        }
        return Object.assign(
          { opId: op.opId, replayed: Boolean(known) },
          this.receipts.get(op.opId),
        );
      });
      if (this.loseAnswers) throw new TypeError("timeout after the server applied it");
      return reply(200, { receipts });
    }
    const receipt = /^\/v1\/sync\/operations\/(.+)$/.exec(url.pathname);
    if (receipt) {
      const found = this.receipts.get(decodeURIComponent(receipt[1]!));
      return found ? reply(200, { opId: receipt[1], ...found }) : reply(404, { code: "not-found" });
    }
    return reply(404, {});
  };
}

let db: Db;
let server: FakeServer;
let deps: SyncDeps;
let files: FakeFiles;
const clock = new TestClock();
const session = (fake: FakeServer, extra: Partial<SyncSession> = {}): SyncSession => ({
  subjectId: "u1",
  workspaceId: "w1",
  fetchJson: fake.handle,
  views: ["attendance.roster", "notices", "guardian.children"],
  ...extra,
});
const mark = (n = 0) => ({
  kind: "attendance.mark.batch.v1",
  institutionId: "w1",
  resourceId: "c1:s1",
  baseVersion: n,
  payload: { entries: [n] },
});

beforeEach(async () => {
  db = await new FakeFactory({ cipher: false }).open("x");
  await migrate(db, fakeCrypto, 1);
  server = new FakeServer();
  server.views = {
    "attendance.roster": {
      items: [
        { resourceType: "roster", resourceId: "c1:s1", revision: 0, payload: { students: [] } },
      ],
    },
    notices: {
      items: [
        { resourceType: "notice", resourceId: "n1", revision: 1, payload: { title: "Closed" } },
      ],
    },
    "guardian.children": {
      items: [
        { resourceType: "child", resourceId: "k1", revision: 0, payload: { name: "Asha" } },
        { resourceType: "child", resourceId: "k2", revision: 0, payload: { name: "Bala" } },
      ],
    },
  };
  files = new FakeFiles();
  deps = { db, crypto: fakeCrypto, clock, files };
});

const cached = (view: string) =>
  db.all<{ resource_id: string }>(
    "select resource_id from cache_record where view = ? order by resource_id",
    [view],
  );

describe("downloading", () => {
  test("bootstraps every view, keeps a cursor, then reads changes", async () => {
    const first = await runSync(deps, session(server), "manual");
    expect(Object.values(first.views)).toEqual(["bootstrapped", "bootstrapped", "bootstrapped"]);
    expect((await cached("guardian.children")).map((r) => r.resource_id)).toEqual(["k1", "k2"]);
    server.log.push({
      view: "notices",
      seq: 1,
      resourceType: "notice",
      resourceId: "n2",
      revision: 1,
      change: "upsert",
      payload: { title: "Fees" },
    });
    const second = await runSync(deps, session(server), "manual");
    expect(second.views["notices"]).toBe("changed");
    expect(second.views["attendance.roster"]).toBe("unchanged");
    expect((await cached("notices")).map((r) => r.resource_id)).toEqual(["n1", "n2"]);
  });

  test("a tombstone purges the record and everything queued about it", async () => {
    await runSync(deps, session(server), "manual");
    await enqueue(db, deps, {
      ...mark(),
      resourceId: "n1",
      kind: "notice.acknowledge.v1",
      payload: { noticeId: "n1" },
    });
    server.down = true;
    server.down = false;
    server.log.push({
      view: "notices",
      seq: 1,
      resourceType: "notice",
      resourceId: "n1",
      revision: 1,
      change: "tombstone",
    });
    server.receipts.clear();
    const dead = await runSync(
      deps,
      {
        ...session(server),
        fetchJson: async (p, i) =>
          p.startsWith("/v1/sync/operations")
            ? new Response("{}", { status: 503 })
            : server.handle(p, i),
      },
      "manual",
    );
    expect(dead.purged).toBe(1);
    expect(await cached("notices")).toHaveLength(0);
    expect(await db.all("select * from tombstone where resource_id = 'n1'")).toHaveLength(1);
    expect(
      await db.all(
        "select * from outbox_operation where resource_id = 'n1' and state in ('queued','draft')",
      ),
    ).toHaveLength(0);
  });

  test("when authority changes the cursor is refused: the device starts again and drops only what it lost", async () => {
    await runSync(deps, session(server), "manual");
    await enqueue(db, deps, { ...mark(), resourceId: "c1:s1" });
    server.epoch = "b";
    server.views["guardian.children"]!.items = [server.views["guardian.children"]!.items[0]!];
    server.down = false;
    // Hold the queued mark back so only the download is under test.
    await db.run("update outbox_operation set state = 'draft'");
    const result = await runSync(deps, session(server), "manual");
    expect(result.views["guardian.children"]).toBe("bootstrapped");
    expect((await cached("guardian.children")).map((r) => r.resource_id)).toEqual(["k1"]);
    expect(result.purged).toBe(1);
    expect(await db.all("select * from tombstone where resource_id = 'k2'")).toHaveLength(1);
    // The draft about a record that is still held was not touched.
    expect(await db.all("select * from outbox_operation")).toHaveLength(1);
  });

  test("a cursor left by another person is never used", async () => {
    await runSync(deps, session(server), "manual");
    server.requests.length = 0;
    await runSync(deps, session(server, { subjectId: "u2" }), "manual");
    expect(server.requests.some((r) => r.startsWith("GET /v1/sync/changes"))).toBe(false);
    expect(server.requests.filter((r) => r.startsWith("GET /v1/sync/bootstrap"))).toHaveLength(3);
  });

  test("a view the server refuses is skipped, offline stops the run, signed-out blocks it", async () => {
    delete server.views["notices"];
    expect((await runSync(deps, session(server), "manual")).views["notices"]).toBe("refused");
    server.down = true;
    expect((await runSync(deps, session(server), "manual")).offline).toBe(true);
    server.down = false;
    server.signedOut = true;
    expect((await runSync(deps, session(server), "manual")).blocked).toBe("auth");
  });
});

describe("uploading", () => {
  test("sends queued operations once and records the receipts", async () => {
    const id = await enqueue(db, deps, mark());
    const result = await runSync(deps, session(server), "manual");
    expect(result.accepted).toBe(1);
    expect((await load(db, id))?.state).toBe("accepted");
    expect(await db.all("select * from operation_receipt")).toHaveLength(1);
    await runSync(deps, session(server), "manual");
    expect(server.applied).toEqual([id]);
  });

  test("a rejected or conflicting answer is final and keeps the server's words", async () => {
    const a = await enqueue(db, deps, mark(1));
    server.receipts.set(a, {
      outcome: "conflict",
      detail: { message: "The register changed." },
      serverRevision: 4,
    });
    const result = await runSync(deps, session(server), "manual");
    expect(result.conflicts).toBe(1);
    const row = await load(db, a);
    expect(row?.state).toBe("conflict");
    expect(row?.last_error).toBe("The register changed.");
  });

  test("a lost answer is uncertain; the receipt is asked for and the operation is not applied twice", async () => {
    const id = await enqueue(db, deps, mark());
    server.loseAnswers = true;
    const first = await runSync(deps, session(server), "manual");
    expect(first.uncertain).toBe(1);
    expect((await load(db, id))?.state).toBe("uncertain");
    server.loseAnswers = false;
    server.requests.length = 0;
    const second = await runSync(deps, session(server), "manual");
    expect((await load(db, id))?.state).toBe("accepted");
    expect(second.accepted).toBe(1);
    expect(server.requests.some((r) => r === "POST /v1/sync/operations")).toBe(false);
    expect(server.applied).toEqual([id]);
  });

  test("an operation the server never received goes back to the queue and is sent", async () => {
    const id = await enqueue(db, deps, mark());
    await db.run("update outbox_operation set state = 'uncertain' where op_id = ?", [id]);
    await runSync(deps, session(server), "manual");
    expect((await load(db, id))?.state).toBe("accepted");
    expect(server.applied).toEqual([id]);
  });

  test("200 marks queued out of order arrive in the device's order, each applied once", async () => {
    const ids: string[] = [];
    for (let i = 0; i < 200; i += 1) ids.push(await enqueue(db, deps, mark(i)));
    server.down = true;
    const offline = await runSync(deps, session(server), "manual");
    expect(offline.offline).toBe(true);
    server.down = false;
    await db.run("update outbox_operation set state = 'queued' where state = 'uncertain'");
    const result = await runSync(deps, session(server), "manual");
    expect(
      result.accepted +
        (await db.all("select * from outbox_operation where state = 'accepted'")).length,
    ).toBeGreaterThanOrEqual(200);
    expect(server.applied).toEqual(ids);
    expect(new Set(server.applied).size).toBe(200);
  });

  test("a signed-out answer puts the batch back without losing it", async () => {
    const id = await enqueue(db, deps, mark());
    server.signedOut = true;
    const result = await runSync(deps, session(server), "manual");
    expect(result.blocked).toBe("auth");
    expect((await load(db, id))?.state).toBe("queued");
  });
});
