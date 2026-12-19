import { useMemo, useState } from "react";
import {
  planProblems,
  unitsOf,
  type SyllabusDetailDto,
  type SyllabusTopicInput,
  type SyllabusUnitInput,
} from "@/lib/domain/curriculum";
import {
  Button,
  DatePicker,
  Field,
  IconPlus,
  IconTrash,
  Input,
  LightIconButton,
  NumberStepper,
  Section,
  Text,
  Textarea,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { discardDraft, publishDraft, saveDraft } from "../../_lib/curriculum-api";

const blankTopic = (): SyllabusTopicInput => ({
  title: "",
  outcomes: "",
  plannedBy: null,
  lessons: 1,
});

/** The plan as it opens for editing; an empty one starts with a unit and a topic to fill in. */
const opening = (topics: Parameters<typeof unitsOf>[0]): SyllabusUnitInput[] =>
  topics.length > 0 ? unitsOf(topics) : [{ title: "", topics: [blankTopic()] }];

/**
 * The plan being written: its units and their topics, each with what a learner should be able to
 * do after it and the day it should be taught by. It is saved whole as the draft; publishing makes
 * it the plan everyone follows, and the one before it is kept.
 */
export function PlanEditor({
  syllabus,
  onChanged,
}: {
  syllabus: SyllabusDetailDto;
  onChanged: (next: SyllabusDetailDto) => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const start = syllabus.draft ?? { note: "", topics: syllabus.topics };
  const [units, setUnits] = useState<SyllabusUnitInput[]>(() => opening(start.topics));
  const [note, setNote] = useState(start.note);
  const [dirty, setDirty] = useState(false);
  const [asking, setAsking] = useState<"publish" | "discard" | null>(null);
  const problems = useMemo(() => planProblems(units), [units]);
  const topicCount = units.reduce((sum, unit) => sum + unit.topics.length, 0);

  function change(next: SyllabusUnitInput[]) {
    setUnits(next);
    setDirty(true);
  }
  const setUnit = (u: number, patch: Partial<SyllabusUnitInput>) => {
    const next = [...units];
    next[u] = { ...next[u]!, ...patch };
    change(next);
  };
  const setTopic = (u: number, t: number, patch: Partial<SyllabusTopicInput>) => {
    const topics = [...units[u]!.topics];
    topics[t] = { ...topics[t]!, ...patch };
    setUnit(u, { topics });
  };

  async function run(action: () => Promise<SyllabusDetailDto>) {
    await runBusy(async () => {
      try {
        const next = await action();
        onChanged(next);
        setUnits(opening(next.draft?.topics ?? next.topics));
        setNote(next.draft?.note ?? "");
        setDirty(false);
        setAsking(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const save = () => saveDraft(syllabus.id, units, note);

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3 slatepencil-px_6 slatepencil-py_3 slatepencil-border-bottom-style_solid slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light mdDown:slatepencil-px_4"
        }
      >
        <Text color="secondary">
          {syllabus.draft
            ? `Draft of version ${syllabus.versions.find((one) => one.status === "draft")?.version ?? ""}${dirty ? ", not saved" : ""}`
            : `Version ${syllabus.published ?? 1} is in force. Changing it starts a new draft.`}
        </Text>
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
          {syllabus.draft && syllabus.published !== null ? (
            <Button variant="ghost" disabled={busy} onClick={() => setAsking("discard")}>
              Discard draft
            </Button>
          ) : null}
          <Button
            variant="outline"
            loading={busy && asking === null}
            disabled={!dirty || problems.length > 0}
            onClick={() => void run(save)}
          >
            Save draft
          </Button>
          <Button
            variant="solid"
            color="accent"
            disabled={
              busy || problems.length > 0 || topicCount === 0 || (!dirty && !syllabus.draft)
            }
            onClick={() => setAsking("publish")}
          >
            Publish
          </Button>
        </div>
      </div>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_6 slatepencil-p_6 slatepencil-ov-y_auto mdDown:slatepencil-p_4"
        }
      >
        {dirty && problems.length > 0 ? (
          <Text color="danger" role="alert">
            {problems[0]}
          </Text>
        ) : null}
        {units.map((unit, u) => (
          <Section.Root key={u}>
            <div className={"slatepencil-d_flex slatepencil-ai_flex-end slatepencil-gap_2"}>
              <Field.Root className={"slatepencil-flex_1"}>
                <Field.Label htmlFor={`unit-${u}`}>{`Unit ${u + 1}`}</Field.Label>
                <Input
                  id={`unit-${u}`}
                  value={unit.title}
                  onValueChange={(title) => setUnit(u, { title })}
                  maxLength={120}
                  autoComplete="off"
                />
              </Field.Root>
              <LightIconButton
                aria-label={`Remove unit ${u + 1}`}
                tooltip="Remove unit"
                onClick={() => change(units.filter((_, i) => i !== u))}
              >
                <IconTrash />
              </LightIconButton>
            </div>
            <ol
              className={
                "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"
              }
            >
              {unit.topics.map((topic, t) => {
                const id = `topic-${u}-${t}`;
                return (
                  <li
                    key={topic.lineage ?? `${u}-${t}`}
                    className={
                      "slatepencil-d_grid slatepencil-grid-tc_minmax(0,_1fr)_160px_128px_auto slatepencil-ai_start slatepencil-gap_2 slatepencil-ps_3 slatepencil-border-inline-start-style_solid slatepencil-bd-s-w_selected slatepencil-bd-c_border.color.light mdDown:slatepencil-grid-tc_minmax(0,_1fr)_auto"
                    }
                  >
                    <div
                      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                    >
                      <Input
                        aria-label={`Topic ${t + 1} of unit ${u + 1}`}
                        placeholder="Topic"
                        value={topic.title}
                        onValueChange={(title) => setTopic(u, t, { title })}
                        maxLength={160}
                        autoComplete="off"
                      />
                      <Textarea
                        aria-label={`Outcomes of ${topic.title || `topic ${t + 1}`}`}
                        placeholder="What a learner can do after it, one per line"
                        value={topic.outcomes}
                        onValueChange={(outcomes) => setTopic(u, t, { outcomes })}
                        resize="auto"
                        maxRows={6}
                        maxLength={2000}
                      />
                    </div>
                    <DatePicker
                      id={`${id}-by`}
                      aria-label={`Taught by, ${topic.title || `topic ${t + 1}`}`}
                      dateFormat={dateOrder}
                      weekStartsOn={1}
                      placeholder={datePlaceholder}
                      value={topic.plannedBy}
                      onChange={(plannedBy) => setTopic(u, t, { plannedBy })}
                    />
                    <NumberStepper
                      aria-label={`Lessons for ${topic.title || `topic ${t + 1}`}`}
                      min={0}
                      max={200}
                      value={topic.lessons}
                      onValueChange={(next) => setTopic(u, t, { lessons: Math.round(next ?? 0) })}
                    />
                    <LightIconButton
                      aria-label={`Remove ${topic.title || `topic ${t + 1}`}`}
                      tooltip="Remove topic"
                      onClick={() => setUnit(u, { topics: unit.topics.filter((_, i) => i !== t) })}
                    >
                      <IconTrash />
                    </LightIconButton>
                  </li>
                );
              })}
            </ol>
            <div>
              <Button
                variant="ghost"
                startIcon={<IconPlus size="var(--t-icon-size-md)" />}
                onClick={() => setUnit(u, { topics: [...unit.topics, blankTopic()] })}
              >
                Add topic
              </Button>
            </div>
          </Section.Root>
        ))}
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_4"
          }
        >
          <Button
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={() => change([...units, { title: "", topics: [blankTopic()] }])}
          >
            Add unit
          </Button>
          <Field.Root className={"slatepencil-w_100% slatepencil-max-w_560px"}>
            <Field.Label htmlFor="plan-note">What changed</Field.Label>
            <Input
              id="plan-note"
              value={note}
              onValueChange={(next) => {
                setNote(next);
                setDirty(true);
              }}
              maxLength={500}
              autoComplete="off"
            />
            <Field.Description>
              Kept with the version, for whoever reads its history.
            </Field.Description>
          </Field.Root>
        </div>
      </div>
      <ConfirmDialog
        open={asking === "publish"}
        title="Publish this plan?"
        body={
          syllabus.published === null
            ? "Everyone teaching it follows this plan from now on, and progress is counted against it."
            : `It replaces version ${syllabus.published}, which is kept. Topics already taught stay taught where they are still in the plan.`
        }
        confirmLabel="Publish"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() =>
          void run(async () => {
            if (dirty) await save();
            return publishDraft(syllabus.id);
          })
        }
      />
      <ConfirmDialog
        open={asking === "discard"}
        title="Discard this draft?"
        body={`The plan in force, version ${syllabus.published ?? ""}, stays as it is.`}
        confirmLabel="Discard"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void run(() => discardDraft(syllabus.id))}
      />
    </div>
  );
}
