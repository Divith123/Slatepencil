import { useEffect, useMemo, useState } from "react";

import {
  Button,
  Heading,
  IconAlignLeft,
  IconUser,
  Input,
  PropertyList,
  Text,
  Form,
} from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { clearSlot, fetchSlot, saveSlot, type PlaceKey } from "../_lib/timetable-api";
import {
  DAY_LABELS,
  timeRange,
  type Busy,
  type DayId,
  type Entry,
  type Period,
  type RoomInUse,
  type Subject,
} from "../_lib/types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { LessonReadHeader } from "./lesson-read-header";
import type { Member } from "@/lib/directory/members";

/**
 * One cell of a section's week. Someone who may edit chooses the subject, teacher and room;
 * teachers already in another class that period are shown but cannot be chosen, and a room in use
 * then is named so it is not booked twice. Anyone else reads it.
 */
export function SlotPanel({
  place,
  label,
  day,
  period,
  subjects,
  members,
  entry,
  canEdit,
  onSaved,
  onCleared,
  onClose,
}: {
  place: PlaceKey;
  /** The section's name, "Class 5 · A". */
  label: string;
  day: DayId;
  period: Period;
  subjects: Subject[];
  members: Member[];
  entry: Entry | undefined;
  canEdit: boolean;
  onSaved: (entry: Entry) => void;
  onCleared: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [busyList, setBusyList] = useState<Busy[] | null>(null);
  const [roomsInUse, setRoomsInUse] = useState<RoomInUse[]>([]);
  const [subjectId, setSubjectId] = useState<string | null>(entry?.subject.id ?? null);
  const [teacherId, setTeacherId] = useState<string | null>(entry?.teacher?.id ?? null);
  const [room, setRoom] = useState(entry?.room ?? "");
  const [saving, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  const { classId, sectionId } = place;
  useEffect(() => {
    let current = true;
    fetchSlot({ classId, sectionId }, day, period.id)
      .then((found) => {
        if (!current) return;
        setBusyList(found.busy);
        setRoomsInUse(found.rooms);
      })
      .catch(() => {
        if (current) setBusyList([]);
      });
    return () => {
      current = false;
    };
  }, [classId, sectionId, day, period.id]);

  const teacherOptions = useMemo(() => {
    const busy = new Map((busyList ?? []).map((item) => [item.teacherId, item.where]));
    return members.map((member) => {
      const elsewhere = busy.get(member.id);
      return {
        value: member.id,
        label: elsewhere ? `${member.name} · in ${elsewhere}` : member.name,
        disabled: elsewhere !== undefined,
      };
    });
  }, [busyList, members]);

  const typedRoom = room.trim().replace(/\s+/g, " ").toLowerCase();
  const roomTaken =
    typedRoom === "" ? undefined : roomsInUse.find((item) => item.room.toLowerCase() === typedRoom);

  const title = `${DAY_LABELS[day]} · ${period.name}`;
  const when = `${DAY_LABELS[day]}, ${timeRange(period)}`;

  async function save() {
    if (subjectId === null) return setError(`Choose a ${lower(terms.subject.one)}.`);
    await runBusy(async () => {
      setError(null);
      try {
        onSaved(
          await saveSlot({ classId, sectionId }, day, period.id, {
            subjectId,
            teacherId,
            room: room.trim(),
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The lesson could not be saved.");
      }
    });
  }

  async function clear() {
    try {
      await clearSlot({ classId, sectionId }, day, period.id);
      onCleared();
    } catch (failure) {
      fail(failure);
    }
  }

  if (!canEdit) {
    return (
      <>
        <LessonReadHeader
          title={title}
          heading={entry ? entry.subject.name : `Free ${lower(terms.period.one)}`}
          detail={`${label} · ${when}`}
          onClose={onClose}
        />
        <PropertyList.Root>
          <PropertyList.Property icon={<IconUser />} label={terms.staff.one} placeholder="Not set">
            {entry?.teacher?.name}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconAlignLeft />} label="Room" placeholder="Not set">
            {entry?.room || null}
          </PropertyList.Property>
        </PropertyList.Root>
      </>
    );
  }

  if (subjects.length === 0) {
    return (
      <>
        <RecordPanelTopBar chip={<Text weight="medium">{title}</Text>} onClose={onClose} />
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_3 slatepencil-p_3"
          }
        >
          <Text color="secondary">{`Add the ${lower(terms.subject.many)} you teach before setting lessons.`}</Text>
          <Button href="/timetable/subjects" variant="solid" color="accent">
            {`Add ${lower(terms.subject.many)}`}
          </Button>
        </div>
      </>
    );
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={title}
      submitLabel="Save lesson"
      busy={saving}
      submitDisabled={roomTaken !== undefined}
      error={error}
      menu={
        entry
          ? { optionsLabel: "Lesson options", deleteLabel: "Clear lesson", onDelete: clear }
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
          {label}
        </Heading>
        <Text color="tertiary">{when}</Text>
      </div>
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="lesson-subjectId" label={terms.subject.one}>
          <OptionSelect
            label={terms.subject.one}
            value={subjectId}
            placeholder={`Choose a ${lower(terms.subject.one)}`}
            options={subjects.map((item) => ({ value: item.id, label: item.name }))}
            onChange={(next) => {
              setSubjectId(next);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="lesson-teacherId" label={terms.staff.one}>
          <OptionSelect
            label={terms.staff.one}
            value={teacherId}
            noneLabel={`No ${lower(terms.staff.one)} yet`}
            options={teacherOptions}
            onChange={(next) => {
              setTeacherId(next);
              setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="lesson-room" label="Room">
          <Input
            autoComplete="off"
            aria-label="Room"
            placeholder="Optional"
            value={room}
            onValueChange={setRoom}
          />
        </Form.Item>
      </div>
      {roomTaken ? (
        <Text color="danger" role="alert" className={"slatepencil-px_3"}>
          {`${roomTaken.room} is used by ${roomTaken.where} in this ${lower(terms.period.one)}.`}
        </Text>
      ) : roomsInUse.length > 0 ? (
        <Text color="tertiary" className={"slatepencil-px_3"}>
          {`Rooms in use then: ${roomsInUse.map((item) => `${item.room} (${item.where})`).join(", ")}.`}
        </Text>
      ) : null}
    </FormPanel>
  );
}
