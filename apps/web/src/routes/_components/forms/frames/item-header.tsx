import type { ReactNode } from "react";

import { IconArrowDown, IconArrowUp, IconTrash, LightIconButton, Text } from "@repo/ui";

/**
 * The head of a numbered item in a list being written: its name and number, anything that goes
 * beside them, and the buttons that move it up and down or remove it.
 */
export function ItemHeader({
  noun,
  number,
  last,
  children,
  onMove,
  onRemove,
}: {
  /** What the item is called, lower case: "question", "step". */
  noun: string;
  number: number;
  last: boolean;
  children?: ReactNode;
  onMove: (by: -1 | 1) => void;
  onRemove: () => void;
}) {
  return (
    <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
      <Text weight="medium" className={"slatepencil-flex_1"}>
        {`${noun.charAt(0).toUpperCase()}${noun.slice(1)} ${number}`}
      </Text>
      {children}
      <LightIconButton
        aria-label={`Move ${noun} ${number} up`}
        tooltip="Move up"
        disabled={number === 1}
        onClick={() => onMove(-1)}
      >
        <IconArrowUp />
      </LightIconButton>
      <LightIconButton
        aria-label={`Move ${noun} ${number} down`}
        tooltip="Move down"
        disabled={last}
        onClick={() => onMove(1)}
      >
        <IconArrowDown />
      </LightIconButton>
      <LightIconButton
        aria-label={`Remove ${noun} ${number}`}
        tooltip={`Remove ${noun}`}
        onClick={onRemove}
      >
        <IconTrash />
      </LightIconButton>
    </div>
  );
}
