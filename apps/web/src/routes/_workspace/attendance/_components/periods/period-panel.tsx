import { Text } from "@repo/ui";

import { fetchPeriodRegister, savePeriodRegister } from "../../_lib/attendance-api";
import { registerName, type PeriodRegister } from "../../_lib/types";
import { RegisterPanelFrame } from "../register/register-panel-frame";
import { useRegisterEditing } from "../register/use-register-editing";
import { formatLongDate } from "@/lib/time/dates";

/**
 * One lesson's register, read off the timetable: the students of its place, each marked present,
 * absent, late or on leave for that lesson. The reading and saving of the register, its revision
 * and batch, the reason a changed mark needs and the conflict when someone saves first, are the
 * work of `useRegisterEditing`, shared with the day's register. A lesson's absence tells no one
 * by itself; the day's register decides who was absent for the day.
 */
export function PeriodRegisterPanel({
  entryId,
  date,
  canEdit,
  onSaved,
  onDirtyChange,
  onClose,
}: {
  entryId: string;
  date: string;
  canEdit: boolean;
  /** The register was saved, so the totals on the page are out of date. */
  onSaved: () => void;
  onDirtyChange: (dirty: boolean) => void;
  onClose: () => void;
}) {
  const editing = useRegisterEditing<PeriodRegister>({
    key: `${entryId}:${date}`,
    load: () => fetchPeriodRegister({ entryId, date }),
    submit: (entries, options) => savePeriodRegister({ entryId, date }, entries, options),
    onSaved,
  });
  const { register } = editing;

  return (
    <RegisterPanelFrame
      editing={editing}
      title={register?.periodName ?? ""}
      canEdit={canEdit}
      onDirtyChange={onDirtyChange}
      onClose={onClose}
    >
      {register ? (
        <>
          <Text color="tertiary">
            {`${register.subjectName} · ${register.startTime}–${register.endTime}`}
          </Text>
          <Text color="tertiary">
            {`${registerName(register)} · ${formatLongDate(register.date)}`}
          </Text>
          {register.teacherName ? (
            <Text color="tertiary">{`With ${register.teacherName}`}</Text>
          ) : null}
        </>
      ) : null}
    </RegisterPanelFrame>
  );
}
