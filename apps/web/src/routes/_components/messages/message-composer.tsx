import type { ReactNode } from "react";

import { MESSAGE_LIMITS } from "@/lib/domain/messages";
import { Button, Textarea } from "@repo/ui";

/** The box a reply is written in, with what can go with it beside the button that sends it. */
export function MessageComposer({
  label,
  value,
  busy,
  extras,
  onChange,
  onSend,
}: {
  label: string;
  value: string;
  busy: boolean;
  extras?: ReactNode;
  onChange: (next: string) => void;
  onSend: () => void;
}) {
  return (
    <form
      noValidate
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
      onSubmit={(event) => {
        event.preventDefault();
        if (value.trim() !== "") onSend();
      }}
    >
      <Textarea
        aria-label={label}
        placeholder={label}
        resize="auto"
        maxRows={10}
        maxLength={MESSAGE_LIMITS.body}
        value={value}
        onValueChange={onChange}
      />
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_4"
        }
      >
        {extras}
        <Button
          type="submit"
          variant="solid"
          color="accent"
          loading={busy}
          disabled={value.trim() === ""}
          className={"slatepencil-ms_auto"}
        >
          Send
        </Button>
      </div>
    </form>
  );
}
