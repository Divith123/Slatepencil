import { Entrance } from "@repo/ui";
import type { ReactNode } from "react";

import { createPortalSlot } from "./portal-slot";

const slot = createPortalSlot();

/** A callback ref for the element in the page header that holds the page's actions. */
export const registerActionsSlot = slot.register;

/** Shows its children in the page header, beside the title. Renders nothing itself. */
export function PageActions({ children }: { children: ReactNode }) {
  return (
    <slot.Slot>
      <Entrance
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2 slatepencil-min-w_0 slatepencil-flex-sh_0"
        }
      >
        {children}
      </Entrance>
    </slot.Slot>
  );
}
