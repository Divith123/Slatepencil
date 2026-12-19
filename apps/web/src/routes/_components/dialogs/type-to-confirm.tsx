import type { ReactNode } from "react";

import { Input, Text } from "@repo/ui";

/**
 * The body of a confirmation that cannot be taken back: what will happen, and a box in which the
 * name of the thing must be typed before the button works. The page keeps the typed text and
 * holds the button back until it matches (`typed.trim() === name`).
 */
export function TypeToConfirm({
  explain,
  name,
  typed,
  onType,
  label,
}: {
  explain: ReactNode;
  name: string;
  typed: string;
  onType: (next: string) => void;
  /** Names the box for assistive technology: "Type the institution's name to confirm". */
  label: string;
}) {
  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
      <Text color="secondary">{explain}</Text>
      <Input
        aria-label={label}
        value={typed}
        onValueChange={onType}
        placeholder={name}
        autoComplete="off"
        spellCheck={false}
      />
    </div>
  );
}
