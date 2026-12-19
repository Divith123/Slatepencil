import { IconFilter, ViewBarPicker } from "@repo/ui";

import { METHOD_LABELS, METHODS, type PaymentMethod } from "../../_lib/types";

export const RECEIPT_STATUS_LABELS = {
  "": "All receipts",
  valid: "Valid",
  voided: "Voided",
} as const;

export type ReceiptStatus = keyof typeof RECEIPT_STATUS_LABELS;

export function MethodButton({
  value,
  onChange,
}: {
  value: PaymentMethod | "";
  onChange: (next: PaymentMethod | "") => void;
}) {
  return (
    <ViewBarPicker
      label="Method"
      title="Method"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={[
        { id: "", label: "All methods" },
        ...METHODS.map((method) => ({ id: method, label: METHOD_LABELS[method] })),
      ]}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(next as PaymentMethod | "")}
    />
  );
}

export function ReceiptStatusButton({
  value,
  onChange,
}: {
  value: ReceiptStatus;
  onChange: (next: ReceiptStatus) => void;
}) {
  return (
    <ViewBarPicker
      label="Status"
      title="Status"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={(Object.keys(RECEIPT_STATUS_LABELS) as ReceiptStatus[]).map((id) => ({
        id,
        label: RECEIPT_STATUS_LABELS[id],
      }))}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(next as ReceiptStatus)}
    />
  );
}
