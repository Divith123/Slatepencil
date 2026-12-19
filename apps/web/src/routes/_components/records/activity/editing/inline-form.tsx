import { useEffect, useRef, type FormEvent, type ReactNode } from "react";

import { Button, Text } from "@repo/ui";

/** A short form that opens inside a tab: its fields, why it was refused, and Cancel and Save. */
export function InlineForm({
  label,
  submitLabel,
  busy,
  submitDisabled = false,
  error,
  onSubmit,
  onCancel,
  children,
}: {
  label: string;
  submitLabel: string;
  busy: boolean;
  submitDisabled?: boolean;
  error: string | null;
  onSubmit: () => void;
  onCancel: () => void;
  children: ReactNode;
}) {
  const form = useRef<HTMLFormElement>(null);

  // A form that opens because the person asked for it takes the cursor to its first field.
  useEffect(() => {
    form.current?.querySelector<HTMLElement>("input, textarea")?.focus();
  }, []);

  function submit(event: FormEvent) {
    event.preventDefault();
    onSubmit();
  }

  return (
    <form
      ref={form}
      aria-label={label}
      onSubmit={submit}
      noValidate
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-p_3"
      }
    >
      {children}
      {error ? (
        <Text color="danger" role="alert">
          {error}
        </Text>
      ) : null}
      <div
        className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2 slatepencil-pt_1"}
      >
        <Button type="button" size="sm" disabled={busy} onClick={onCancel}>
          Cancel
        </Button>
        <Button
          type="submit"
          size="sm"
          variant="solid"
          color="accent"
          loading={busy}
          disabled={submitDisabled}
        >
          {submitLabel}
        </Button>
      </div>
    </form>
  );
}
