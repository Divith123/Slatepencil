import type { ReactNode } from "react";

import { FloatingBar, LightButton, Text } from "@repo/ui";

/** The bar over a list that says how many rows are ticked and offers what can be done with them. */
export function SelectionBar({
  count,
  label,
  actions,
  onDelete,
  onClear,
}: {
  count: number;
  /** Names the bar: "Selected classes". */
  label: string;
  /** Buttons for other things that can be done with the rows, such as "Add charge". */
  actions?: ReactNode;
  /** Leave out when the viewer may not delete. */
  onDelete?: () => void;
  onClear: () => void;
}) {
  return (
    <FloatingBar open={count > 0} aria-label={label}>
      <Text weight="medium" className={"slatepencil-px_2"}>
        {count} selected
      </Text>
      {actions}
      {onDelete ? (
        <LightButton color="danger" onClick={onDelete}>
          Delete
        </LightButton>
      ) : null}
      <LightButton onClick={onClear}>Clear</LightButton>
    </FloatingBar>
  );
}
