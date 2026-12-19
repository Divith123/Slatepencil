import { useEffect, useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import {
  Button,
  Chip,
  Heading,
  IconClipboard,
  IconTask,
  LightButton,
  Tag,
  Text,
  useToast,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { PageActions } from "@/lib/shell/page-actions";
import { usePageTitle } from "@/lib/shell/page-title";
import { useBusy } from "@/lib/ui/busy";
import { useFormatDate } from "@/lib/time/date-format-context";
import { STATE_LABELS, type HomeworkState } from "../../_lib/types";
import { useHomework } from "../../_lib/use-homework";
import { RegisterRows, stateTally } from "./register-rows";
import { STATE_COLORS, draftIsWhole, draftsOf, markOf, type Draft } from "./register-state";

/**
 * One assignment and its register: everyone the work reaches, with what has come in from each.
 * Edits are kept here until saved; the server judges each move and refuses what breaks its rules,
 * in words shown to the person who made it.
 */
export function HomeworkPage({ homeworkId }: { homeworkId: string }) {
  const router = useRouter();
  const formatDate = useFormatDate();
  const record = useHomework(homeworkId);
  const { homework } = record;
  const { enqueueToast } = useToast();
  const [draft, setDraft] = useState<Map<string, Draft>>(new Map());
  const [asking, setAsking] = useState(false);
  const [busy, runBusy] = useBusy();
  usePageTitle(homework ? homework.title : undefined);

  // The server's copy is the truth; a load or a save starts the draft anew from it.
  useEffect(() => {
    if (homework) setDraft(draftsOf(homework));
  }, [homework]);

  const saved = useMemo(
    () => (homework ? draftsOf(homework) : new Map<string, Draft>()),
    [homework],
  );
  const changed = useMemo(
    () =>
      (homework?.rows ?? [])
        .filter((row) => {
          const now = draft.get(row.studentId);
          const before = saved.get(row.studentId);
          return (
            now !== undefined &&
            (now.state !== before?.state ||
              now.handedOn !== before?.handedOn ||
              now.note !== before?.note ||
              now.feedback !== before?.feedback)
          );
        })
        .map((row) => ({ row, now: draft.get(row.studentId) as Draft })),
    [homework, draft, saved],
  );
  const dirty = changed.length > 0;
  const whole = changed.every((one) => draftIsWhole(one.now));

  function mark(studentId: string, patch: Partial<Draft>) {
    setDraft((current) => {
      const next = new Map(current);
      const entry = next.get(studentId) ?? {
        state: "assigned" as HomeworkState,
        handedOn: null,
        note: "",
        feedback: "",
      };
      next.set(studentId, { ...entry, ...patch });
      return next;
    });
  }

  async function save() {
    if (!dirty || !whole) return;
    await runBusy(async () => {
      try {
        await record.save(changed.map((one) => markOf(one.row.studentId, one.now)));
        enqueueToast({ variant: "success", children: "Marks saved", duration: 2000 });
      } catch (failure) {
        record.fail(failure);
      }
    });
  }

  async function remove() {
    await runBusy(async () => {
      try {
        await record.remove();
        setAsking(false);
        router.push("/homework");
      } catch (failure) {
        record.fail(failure);
        setAsking(false);
      }
    });
  }

  if (!homework) {
    return record.failed ? (
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_3 slatepencil-p_6"
        }
      >
        <Text color="danger" role="alert">
          {record.failed}
        </Text>
        <Button onClick={() => router.push("/homework")}>Back to assignments</Button>
      </div>
    ) : (
      <PanelPlaceholder error={null} />
    );
  }

  return (
    <>
      {homework.can.edit && dirty ? (
        <PageActions>
          <LightButton disabled={busy} onClick={() => setDraft(draftsOf(homework))}>
            Undo changes
          </LightButton>
          <Button variant="solid" color="accent" loading={busy} disabled={!whole} onClick={save}>
            {changed.length > 1 ? `Save ${changed.length} marks` : "Save mark"}
          </Button>
        </PageActions>
      ) : null}
      {homework.can.delete ? (
        <PageActions>
          <LightButton onClick={() => setAsking(true)}>Delete assignment</LightButton>
        </PageActions>
      ) : null}

      <div
        className={
          "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto slatepencil-flex-d_column"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_6 slatepencil-pt_5"
          }
        >
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
            <Chip variant="soft" startElement={<IconClipboard size="var(--t-icon-size-md)" />}>
              {homework.section
                ? `${homework.class.name} ${homework.section.name}`
                : homework.class.name}
            </Chip>
            <Chip variant="soft">{homework.subject.name}</Chip>
            <Chip variant="soft" startElement={<IconTask size="var(--t-icon-size-md)" />}>
              {`Due ${formatDate(homework.dueOn)}`}
            </Chip>
          </div>
          <Heading level={1} size="xl">
            {homework.title}
          </Heading>
          <Text color="tertiary">{`Set by ${homework.assignedByName}`}</Text>
          {homework.instructions ? (
            <Text color="secondary" className={"slatepencil-white-space_pre-line"}>
              {homework.instructions}
            </Text>
          ) : null}
        </div>

        <div
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_1 slatepencil-px_6 slatepencil-pt_3"
          }
        >
          {(Object.keys(STATE_LABELS) as HomeworkState[]).map((state) => {
            const tally = stateTally(homework.rows, state, draft);
            return tally > 0 ? (
              <Tag key={state} color={STATE_COLORS[state]} weight="medium">
                {`${tally} ${STATE_LABELS[state].toLowerCase()}`}
              </Tag>
            ) : null;
          })}
          {homework.progress.late > 0 ? (
            <Tag color="amber" weight="medium">
              {`${homework.progress.late} late`}
            </Tag>
          ) : null}
          {homework.progress.missing > 0 ? (
            <Tag color="red" weight="medium">
              {`${homework.progress.missing} missing`}
            </Tag>
          ) : null}
        </div>

        <RegisterRows homework={homework} draft={draft} onMark={mark} />
      </div>

      {homework.can.delete ? (
        <ConfirmDialog
          open={asking}
          title="Delete assignment"
          body={`"${homework.title}" will be deleted, with every mark recorded for it. Work that has already come in keeps the assignment instead.`}
          confirmLabel="Delete"
          tone="danger"
          busy={busy}
          onCancel={() => setAsking(false)}
          onConfirm={remove}
        />
      ) : null}
    </>
  );
}
