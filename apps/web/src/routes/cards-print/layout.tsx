import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { WorkspaceTerms } from "@/lib/institution/workspace-terms";

/** A sheet of cards is worded for the institution that issues them. */
function CardsPrintLayout({ children }: { children: ReactNode }) {
  return <WorkspaceTerms>{children}</WorkspaceTerms>;
}

export const Route = createFileRoute("/cards-print")({
  component: () => (
    <CardsPrintLayout>
      <Outlet />
    </CardsPrintLayout>
  ),
});
