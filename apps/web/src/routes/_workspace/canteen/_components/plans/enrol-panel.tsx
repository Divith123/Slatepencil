import { useEffect, useState } from "react";

import { DatePicker, Field, Text } from "@repo/ui";

import { SLOT_LABELS, type PlanDto } from "@/lib/domain/canteen";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StudentField } from "@/routes/_components/forms/fields/student-field";
import { useMoney } from "@/lib/format/currency-context";
import { useDateOrder } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { enrol, fetchPlans } from "../../_lib/canteen-api";
import { daysSentence } from "../../_lib/words";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";
import type { StudentSummary } from "@/lib/directory/students";

/** `YYYY-MM-DD` a number of days after another. */
function after(day: string, days: number): string {
  const date = new Date(`${day}T00:00:00Z`);
  date.setUTCDate(date.getUTCDate() + days);
  return date.toISOString().slice(0, 10);
}

/**
 * Signing someone up for a meal plan. The price comes out of their wallet at once, so the panel
 * says what it will cost; if the wallet cannot pay, the server refuses and nothing is kept.
 */
export function EnrolPanel({
  today,
  onDone,
  onClose,
}: {
  today: string;
  onDone: () => void;
  onClose: () => void;
}) {
  const money = useMoney();
  const dateOrder = useDateOrder();
  const [pupil, setPupil] = useState<StudentSummary | null>(null);
  const [plans, setPlans] = useState<PlanDto[]>([]);
  const [planId, setPlanId] = useState<string | null>(null);
  const [from, setFrom] = useState<string | null>(today || null);
  const [until, setUntil] = useState<string | null>(today ? after(today, 29) : null);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetchPlans(false)
      .then(setPlans)
      .catch(() => setError("The meal plans could not be loaded."));
  }, []);

  const plan = plans.find((one) => one.id === planId) ?? null;
  const backwards = from !== null && until !== null && until < from;

  async function save() {
    if (!pupil || !plan || !from || !until) return;
    await runBusy(async () => {
      setError(null);
      try {
        await enrol({ studentId: pupil.id, planId: plan.id, fromDay: from, toDay: until });
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That plan could not be started.");
      }
    });
  }

  return (
    <FormPanel
      title="Start a meal plan"
      submitLabel={plan ? `Start and take ${money(plan.price)}` : "Start plan"}
      busy={busy}
      submitDisabled={!pupil || !plan || !from || !until || backwards}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <StudentField id="enrol-student" value={pupil} onChange={setPupil} />
        <Field.Root>
          <Field.Label htmlFor="enrol-plan">Plan</Field.Label>
          <OptionSelect
            id="enrol-plan"
            value={planId}
            placeholder="Choose a plan"
            options={plans.map((one) => ({
              value: one.id,
              label: `${one.name}, ${SLOT_LABELS[one.slot]}, ${money(one.price)}`,
            }))}
            onChange={setPlanId}
          />
          {plan ? (
            <Text color="tertiary">{`${SLOT_LABELS[plan.slot]}, ${daysSentence(plan.weekdays)}.`}</Text>
          ) : null}
        </Field.Root>
        <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
          <Field.Root>
            <Field.Label>First day</Field.Label>
            <DatePicker
              aria-label="First day of the plan"
              value={from}
              minDate={today || undefined}
              dateFormat={dateOrder}
              clear="none"
              onChange={setFrom}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label>Last day</Field.Label>
            <DatePicker
              aria-label="Last day of the plan"
              value={until}
              minDate={from ?? undefined}
              dateFormat={dateOrder}
              clear="none"
              onChange={setUntil}
            />
          </Field.Root>
        </div>
        {pupil ? (
          <Text color="tertiary">{`${fullName(pupil)}'s wallet pays for it now. A plan that has not started can be cancelled for a full refund.`}</Text>
        ) : null}
      </div>
    </FormPanel>
  );
}
