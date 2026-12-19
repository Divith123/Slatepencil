import type { ReactNode } from "react";

import { SidePanel } from "@repo/ui";

import { SidePanelPortal, useSidePanelWidth } from "@/lib/shell/side-panel";

/** The side panel beside a list: placed in the shell, at the width the person last chose. */
export function RecordSidePanel({
  open,
  label,
  children,
}: {
  open: boolean;
  label: string;
  children: ReactNode;
}) {
  const { width, setWidth } = useSidePanelWidth();

  return (
    <SidePanelPortal>
      <SidePanel.Root open={open} aria-label={label} width={width} onWidthChange={setWidth}>
        {children}
      </SidePanel.Root>
    </SidePanelPortal>
  );
}
