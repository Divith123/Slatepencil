import { Text } from "@repo/ui";

import { fetchRegister, saveRegister, type RegisterKey } from "../../_lib/attendance-api";
import { registerName, type Register } from "../../_lib/types";
import { RegisterPanelFrame } from "./register-panel-frame";
import { useRegisterEditing } from "./use-register-editing";
import { formatLongDate } from "@/lib/time/dates";

/**
 * One register: the students of a section for a day, each marked present, absent, late or on
 * leave. Edits are kept here until saved; `onDirtyChange` tells the page whether any are waiting,
 * so it can ask before they are thrown away. The reading and saving of the register, its revision
 * and batch, the reason a changed mark needs and the conflict when someone saves first, are the
 * work of `useRegisterEditing`, shared with a lesson's register.
 */
export function RegisterPanel({
  place,
  canEdit,
  onSaved,
  onDirtyChange,
  onClose,
}: {
  place: RegisterKey;
  canEdit: boolean;
  /** The register was saved, so the totals on the page are out of date. */
  onSaved: () => void;
  onDirtyChange: (dirty: boolean) => void;
  onClose: () => void;
}) {
  const { classId, sectionId, date } = place;
  const editing = useRegisterEditing<Register>({
    key: `${classId}:${sectionId ?? ""}:${date}`,
    load: () => fetchRegister({ classId, sectionId, date }),
    submit: (entries, options) => saveRegister(place, entries, options),
    onSaved,
  });
  const { register } = editing;

  return (
    <RegisterPanelFrame
      editing={editing}
      title={register ? registerName(register) : ""}
      canEdit={canEdit}
      onDirtyChange={onDirtyChange}
      onClose={onClose}
    >
      {register ? <Text color="tertiary">{formatLongDate(register.date)}</Text> : null}
    </RegisterPanelFrame>
  );
}
