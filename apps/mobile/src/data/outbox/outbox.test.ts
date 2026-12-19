import { beforeEach, describe, expect, test } from "vitest";

import { migrate } from "../db/schema";
import { IllegalTransitionError, OfflineNotAllowedError } from "../errors";
import { backoff, canonicalJson, due, enqueue, load, move, queueDraft } from "./outbox";
import { canMove } from "./states";
import type { Db } from "../ports";
import { fakeCrypto, FakeFactory, TestClock } from "../testing/fakes";

let db: Db;
const clock = new TestClock();
const deps = { crypto: fakeCrypto, clock };
const input = (extra: object = {}) => ({
  kind: "attendance.mark.batch.v1",
  institutionId: "w1",
  resourceId: "c1:s1",
  baseVersion: 0,
  payload: { b: 2, a: 1 },
  ...extra,
});

beforeEach(async () => {
  db = await new FakeFactory({ cipher: false }).open("x");
  await migrate(db, fakeCrypto, 1);
});

describe("the lifecycle of an operation", () => {
  test("only the permitted moves exist", () => {
    expect(canMove("draft", "queued")).toBe(true);
    expect(canMove("queued", "transmitting")).toBe(true);
    expect(canMove("transmitting", "uncertain")).toBe(true);
    expect(canMove("uncertain", "queued")).toBe(true);
    expect(canMove("queued", "accepted")).toBe(false);
    expect(canMove("accepted", "queued")).toBe(false);
    expect(canMove("rejected", "queued")).toBe(false);
    expect(canMove("conflict", "accepted")).toBe(false);
  });

  test("an illegal move throws and changes nothing", async () => {
    const id = await enqueue(db, deps, input());
    await expect(move(db, deps, id, "accepted")).rejects.toBeInstanceOf(IllegalTransitionError);
    expect((await load(db, id))?.state).toBe("queued");
  });
});

describe("queuing an intent", () => {
  test("numbers operations in the device's order and hashes the canonical payload", async () => {
    const a = await enqueue(db, deps, input());
    const b = await enqueue(db, deps, input({ payload: { a: 1, b: 2 } }));
    const first = await load(db, a);
    const second = await load(db, b);
    expect([first?.client_sequence, second?.client_sequence]).toEqual([1, 2]);
    expect(first?.payload).toBe(second?.payload);
    expect(first?.payload_hash).toBe(second?.payload_hash);
    expect(canonicalJson({ b: [2, { d: 1, c: undefined }], a: null })).toBe(
      '{"a":null,"b":[2,{"d":1}]}',
    );
  });

  test("never queues money, payroll, refunds or published grades", async () => {
    for (const kind of [
      "fees.payment.record.v1",
      "payroll.approve.v1",
      "refund.execute.v1",
      "grade.publish.v1",
      "unknown.v1",
    ]) {
      await expect(enqueue(db, deps, input({ kind }))).rejects.toBeInstanceOf(
        OfflineNotAllowedError,
      );
    }
    expect(await db.all("select * from outbox_operation")).toHaveLength(0);
  });

  test("a draft is not sent until it is queued", async () => {
    const id = await enqueue(db, deps, input({ draft: true }));
    expect(await due(db, clock.now(), 10)).toHaveLength(0);
    await queueDraft(db, deps, id);
    expect(await due(db, clock.now(), 10)).toHaveLength(1);
  });

  test("holds an operation until the one it depends on has finished", async () => {
    const first = await enqueue(db, deps, input());
    const second = await enqueue(db, deps, input({ dependsOn: [first] }));
    expect((await due(db, clock.now(), 10)).map((r) => r.op_id)).toEqual([first]);
    await move(db, deps, first, "transmitting");
    await move(db, deps, first, "accepted");
    expect((await due(db, clock.now(), 10)).map((r) => r.op_id)).toEqual([second]);
  });

  test("respects the time of the next attempt", async () => {
    const id = await enqueue(db, deps, input());
    await move(db, deps, id, "transmitting", { attempt: true });
    await move(db, deps, id, "queued", { retryAt: clock.now() + 60_000, error: "x" });
    expect(await due(db, clock.now(), 10)).toHaveLength(0);
    expect(await due(db, clock.now() + 60_001, 10)).toHaveLength(1);
  });

  test("backs off, with a ceiling", () => {
    expect(backoff(0, 0.5)).toBe(2_000);
    expect(backoff(3, 0.5)).toBe(16_000);
    expect(backoff(30, 0.5)).toBe(300_000);
  });
});
