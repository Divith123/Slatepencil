import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { WorkspaceTerms } from "@/lib/institution/workspace-terms";

/** A receipt is worded for the institution that issued it. */
function ReceiptsLayout({ children }: { children: ReactNode }) {
  return <WorkspaceTerms>{children}</WorkspaceTerms>;
}

export const Route = createFileRoute("/receipts")({
  component: () => (
    <ReceiptsLayout>
      <Outlet />
    </ReceiptsLayout>
  ),
});
