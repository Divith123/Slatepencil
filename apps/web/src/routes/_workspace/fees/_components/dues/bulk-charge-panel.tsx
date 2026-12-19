import { counted } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { createCharges } from "../../_lib/fees-api";
import { blankDraft, ChargeFields, useChargeDraft } from "../student/charge-form";
import { useBusy } from "@/lib/ui/busy";

/** Charges the same amount to everyone ticked, for a fine, an extra fee or a late payment. */
export function BulkChargePanel({
  studentIds,
  currency,
  today,
  onCharged,
  onClose,
}: {
  studentIds: string[];
  currency: string;
  today: string;
  onCharged: (count: number) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const charge = useChargeDraft({ ...blankDraft(), dueDate: today }, currency);
  const [busy, runBusy] = useBusy();
  const label = `Charge ${counted(studentIds.length, terms.person)}`;

  async function submit() {
    const input = charge.read();
    if (!input) return;
    await runBusy(async () => {
      try {
        onCharged(await createCharges(studentIds, input));
      } catch (failure) {
        charge.setError(
          failure instanceof Error ? failure.message : "The charge could not be added.",
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={label}
      submitLabel={label}
      busy={busy}
      error={charge.error}
      onSubmit={submit}
      onClose={onClose}
    >
      <ChargeFields {...charge.fields} />
    </FormPanel>
  );
}
