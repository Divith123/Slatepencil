import { useMemo, useState } from "react";

import {
  Heading,
  IconAlignLeft,
  IconBook,
  IconUser,
  Input,
  PropertyList,
  Text,
  Form,
} from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { arrangeCover, clearCover } from "../../_lib/timetable-api";
import { timeRange, type CoverLesson, type Period } from "../../_lib/types";
import { LessonReadHeader } from "../../_components/lesson-read-header";
import type { Member } from "@/lib/directory/members";
import { formatLongDate } from "@/lib/time/dates";

/**
 * One lesson on one date: who teaches it, and who takes it while they are away. Someone who may edit
 * the timetable chooses the substitute; people teaching or covering another lesson then are shown
 * but cannot be chosen. Anyone else reads it.
 */
export function CoverPanel({
  lesson,
  date,
  period,
  members,
  busy,
  canEdit,
  onSaved,
  onClose,
}: {
  lesson: CoverLesson;
  date: string;
  period: Period;
  members: Member[];
  /** Everyone teaching or covering a lesson in this period on this date. */
  busy: ReadonlySet<string>;
  canEdit: boolean;
  onSaved: (lesson: CoverLesson) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [substituteId, setSubstituteId] = useState<string | null>(
    lesson.cover?.substitute.id ?? null,
  );
  const [reason, setReason] = useState(lesson.cover?.reason ?? "");
  const [saving, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const where = {
    classId: lesson.classId,
    sectionId: lesson.sectionId,
    periodId: lesson.periodId,
    date,
  };
  const title = `${period.name} · ${lesson.place}`;
  const when = `${formatLongDate(date)}, ${timeRange(period)}`;

  const options = useMemo(
    () =>
      members.map((member) => {
        const own = member.id === lesson.teacher?.id;
        // The person already covering this lesson is free to stay on it.
        const taken = busy.has(member.id) && member.id !== lesson.cover?.substitute.id;
        return {
          value: member.id,
          label: own
            ? `${member.name} · their own lesson`
            : taken
              ? `${member.name} · busy then`
              : member.name,
          disabled: own || taken,
        };
      }),
    [members, busy, lesson],
  );

  async function save() {
    if (substituteId === null) return setError("Choose who takes the lesson.");
    await runBusy(async () => {
      setError(null);
      try {
        onSaved(await arrangeCover(where, { substituteId, reason: reason.trim() }));
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The cover could not be saved.");
      }
    });
  }

  async function remove() {
    try {
      await clearCover(where);
      onSaved({ ...lesson, cover: null });
    } catch (failure) {
      fail(failure);
    }
  }

  const facts = (
    <>
      <PropertyList.Property icon={<IconBook />} label={terms.subject.one}>
        {lesson.subject.name}
      </PropertyList.Property>
      <PropertyList.Property icon={<IconUser />} label={terms.staff.one} placeholder="Not set">
        {lesson.teacher?.name}
      </PropertyList.Property>
      <PropertyList.Property icon={<IconAlignLeft />} label="Room" placeholder="Not set">
        {lesson.room || null}
      </PropertyList.Property>
    </>
  );

  if (!canEdit) {
    return (
      <>
        <LessonReadHeader
          title={title}
          heading={lesson.cover ? `Covered by ${lesson.cover.substitute.name}` : "Not covered"}
          detail={when}
          onClose={onClose}
        />
        <PropertyList.Root>
          {facts}
          <PropertyList.Property icon={<IconAlignLeft />} label="Reason" placeholder="Not given">
            {lesson.cover?.reason || null}
          </PropertyList.Property>
        </PropertyList.Root>
      </>
    );
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={title}
      submitLabel={lesson.cover ? "Save cover" : "Arrange cover"}
      busy={saving}
      error={error}
      menu={
        lesson.cover
          ? { optionsLabel: "Cover options", deleteLabel: "Remove cover", onDelete: remove }
          : undefined
      }
      onSubmit={save}
      onClose={onClose}
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5 slatepencil-px_3 slatepencil-pt_3"
        }
      >
        <Heading level={2} size="lg">
          {lesson.place}
        </Heading>
        <Text color="tertiary">{when}</Text>
      </div>
      <PropertyList.Root>{facts}</PropertyList.Root>
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="cover-substituteId" label="Taken by">
          <OptionSelect
            label="Taken by"
            value={substituteId}
            placeholder={`Choose a ${lower(terms.staff.one)}`}
            options={options}
            onChange={(next) => {
              setSubstituteId(next);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="cover-reason" label="Reason">
          <Input
            autoComplete="off"
            aria-label="Reason"
            placeholder="Optional, such as on leave"
            maxLength={120}
            value={reason}
            onValueChange={setReason}
          />
        </Form.Item>
      </div>
      {lesson.cover ? (
        <Text color="tertiary" className={"slatepencil-px_3"}>
          {`Arranged by ${lesson.cover.byName}.`}
        </Text>
      ) : null}
    </FormPanel>
  );
}
