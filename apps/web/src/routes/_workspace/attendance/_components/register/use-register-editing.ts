import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { useToast } from "@repo/ui";

import {
  newBatchId,
  RegisterConflict,
  type Mark,
  type SaveOptions,
} from "../../_lib/attendance-api";
import type { AttendanceStatus, RegisterChange, RegisterStudent } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";

export interface MarkingEntry {
  status: AttendanceStatus | null;
  note: string;
}

/** The part of a register that editing works on, shared by a day's register and a lesson's. */
export interface EditableRegister {
  students: RegisterStudent[];
  revision: number;
  corrections: number;
  changes: RegisterChange[];
}

const entriesOf = (register: EditableRegister): Map<string, MarkingEntry> =>
  new Map(register.students.map((item) => [item.id, { status: item.status, note: item.note }]));

/**
 * Reading a register and saving marks on it, shared by the day's register and a lesson's: the
 * draft of pending edits, the marks that changed, and the save itself. A save carries the revision
 * the panel read and the id of its batch, so someone else saving first turns it away with the
 * register as it stands, and the same batch sent twice is answered once, never counted twice.
 * Changing a mark that stands asks for a reason first (`askingReason`), which travels with the save.
 */
export function useRegisterEditing<R extends EditableRegister>({
  load,
  submit,
  onSaved,
  key,
}: {
  load: () => Promise<R>;
  submit: (entries: Mark[], options: SaveOptions) => Promise<R>;
  /** The register was saved or turned away, so the totals on the page are out of date. */
  onSaved: () => void;
  /** When this changes, the register is read again. */
  key: string;
}) {
  const { enqueueToast } = useToast();
  const fail = useFailureToast();
  const [register, setRegister] = useState<R | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [draft, setDraft] = useState<Map<string, MarkingEntry>>(new Map());
  const [conflict, setConflict] = useState(false);
  const [askingReason, setAskingReason] = useState(false);
  const [busy, runBusy] = useBusy();
  // One batch id until a save is known to have landed, so a retry of an uncertain save is
  // answered as the same batch instead of counted twice.
  const batch = useRef(newBatchId());

  const latest = useRef({ load, submit, onSaved });
  useEffect(() => {
    latest.current = { load, submit, onSaved };
  });

  useEffect(() => {
    let current = true;
    latest.current
      .load()
      .then((loaded) => {
        if (!current) return;
        setRegister(loaded);
        setDraft(entriesOf(loaded));
        setConflict(false);
      })
      .catch((failure: unknown) => {
        if (current) {
          setFailed(
            failure instanceof Error ? failure.message : "The register could not be loaded.",
          );
        }
      });
    return () => {
      current = false;
    };
  }, [key]);

  const saved = useMemo(
    () => (register ? entriesOf(register) : new Map<string, MarkingEntry>()),
    [register],
  );
  const changed = useMemo(
    () =>
      [...draft].filter(([id, entry]) => {
        const before = saved.get(id);
        return before?.status !== entry.status || before?.note !== entry.note;
      }),
    [draft, saved],
  );
  const dirty = changed.length > 0;

  /** Whether any pending edit touches a mark that stands, which the server wants a reason for. */
  const touchesCommitted = useMemo(
    () => changed.some(([id]) => (saved.get(id)?.status ?? null) !== null),
    [changed, saved],
  );

  const atHand = useRef({ register, changed, touchesCommitted });
  useEffect(() => {
    atHand.current = { register, changed, touchesCommitted };
  });

  const onMark = useCallback((id: string, patch: Partial<MarkingEntry>) => {
    setDraft((current) => {
      const next = new Map(current);
      const entry = next.get(id) ?? { status: null, note: "" };
      next.set(id, { ...entry, ...patch });
      return next;
    });
  }, []);

  const onMarkAllPresent = useCallback(() => {
    setDraft((current) => {
      const next = new Map(current);
      for (const [id, entry] of current) {
        // Someone already marked away or late keeps their mark; the rest are there.
        if (entry.status === null) next.set(id, { ...entry, status: "present" });
      }
      return next;
    });
  }, []);

  const undo = useCallback(
    () =>
      setDraft((current) =>
        atHand.current.register ? entriesOf(atHand.current.register) : current,
      ),
    [],
  );

  const commit = useCallback(
    (reason?: string) => {
      const { register: current, changed: pending, touchesCommitted: needsReason } = atHand.current;
      if (current === null || pending.length === 0) return;
      if (needsReason && reason === undefined) {
        setAskingReason(true);
        return;
      }
      setAskingReason(false);
      const entries: Mark[] = pending.map(([studentId, entry]) => ({
        studentId,
        status: entry.status,
        note: entry.status === null || entry.status === "present" ? "" : entry.note,
      }));
      void runBusy(async () => {
        try {
          const next = await latest.current.submit(entries, {
            revision: current.revision,
            batchId: batch.current,
            ...(reason === undefined ? {} : { reason }),
          });
          batch.current = newBatchId();
          setRegister(next);
          setDraft(entriesOf(next));
          setConflict(false);
          latest.current.onSaved();
          enqueueToast({ variant: "success", children: "Attendance saved", duration: 2000 });
        } catch (failure) {
          if (failure instanceof RegisterConflict) {
            // Someone saved first: show the register as the server has it, marks unmade.
            batch.current = newBatchId();
            setRegister(failure.register as unknown as R);
            setDraft(entriesOf(failure.register));
            setConflict(true);
            latest.current.onSaved();
            return;
          }
          fail(failure);
        }
      });
    },
    [enqueueToast, fail, runBusy],
  );

  return {
    register,
    failed,
    draft,
    conflict,
    askingReason,
    dismissReason: () => setAskingReason(false),
    busy,
    dirty,
    onMark,
    onMarkAllPresent,
    undo,
    commit,
  };
}

export type RegisterEditing<R extends EditableRegister> = ReturnType<typeof useRegisterEditing<R>>;
