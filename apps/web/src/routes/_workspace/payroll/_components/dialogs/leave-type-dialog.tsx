import { useState } from "react";
import { Checkbox, Field, Input, Text, useToast } from "@repo/ui";

import type { LeaveType } from "@/lib/domain/payroll";
import { useBusy } from "@/lib/ui/busy";
import { createLeaveType, updateLeaveType } from "../../_lib/payroll-api";
import { FormDialog } from "./form-dialog";
export function LeaveTypeDialog({
  initial,
  onSaved,
  onClose,
}: {
  initial: LeaveType | null;
  onSaved: (types: LeaveType[]) => void;
  onClose: () => void;
}) {
  const [typeForm, setTypeForm] = useState(() => ({
    id: initial?.id ?? null,
    values: {
      name: initial?.name ?? "",
      paid: initial?.paid ?? true,
      daysPerYear: String(initial?.daysPerYear ?? 0),
    },
  }));
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const { enqueueToast } = useToast();
  async function saveType() {
    if (!typeForm) return;
    const name = typeForm.values.name.trim();
    if (name === "") {
      setError("Give the leave a name.");
      return;
    }
    const daysPerYear = Number(typeForm.values.daysPerYear);
    if (
      typeForm.values.daysPerYear.trim() === "" ||
      !Number.isInteger(daysPerYear) ||
      daysPerYear < 0 ||
      daysPerYear > 366
    ) {
      setError("Enter a whole number of days from 0 to 366.");
      return;
    }
    await runBusy(async () => {
      setError(null);
      try {
        const body = {
          name,
          paid: typeForm.values.paid,
          daysPerYear,
        };
        const saved = typeForm.id
          ? await updateLeaveType(typeForm.id, body)
          : await createLeaveType(body);
        onSaved(saved.types);
        enqueueToast({
          variant: "success",
          children: "The leave kind is on file.",
          duration: 3000,
        });
      } catch (failure) {
        setError(
          failure instanceof Error ? failure.message : "That leave kind could not be saved.",
        );
      }
    });
  }

  return (
    <FormDialog
      title={typeForm?.id ? "Edit the leave kind" : "New leave kind"}
      submitLabel="Save"
      open
      busy={busy}
      error={error}
      onSubmit={() => void saveType()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="leave-type-name">Name</Field.Label>
          <Input
            id="leave-type-name"
            value={typeForm?.values.name ?? ""}
            onValueChange={(name) =>
              setTypeForm((form) => (form ? { ...form, values: { ...form.values, name } } : form))
            }
            maxLength={60}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="leave-type-days">Days a year</Field.Label>
          <Input
            id="leave-type-days"
            type="number"
            inputMode="numeric"
            min={0}
            max={366}
            value={typeForm?.values.daysPerYear ?? "0"}
            onValueChange={(daysPerYear) =>
              setTypeForm((form) =>
                form ? { ...form, values: { ...form.values, daysPerYear } } : form,
              )
            }
          />
          <Field.Description>Zero means the year carries no fixed allowance.</Field.Description>
        </Field.Root>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          <Checkbox
            aria-label="Paid leave"
            checked={typeForm?.values.paid ?? true}
            onCheckedChange={(paid) =>
              setTypeForm((form) => (form ? { ...form, values: { ...form.values, paid } } : form))
            }
          >
            Paid leave
          </Checkbox>
          <Text color="tertiary">
            {typeForm?.values.paid
              ? "Paid leave: the days are not held back from the pay."
              : "Unpaid leave: each day is held back from the pay."}
          </Text>
        </div>
      </div>
    </FormDialog>
  );
}
