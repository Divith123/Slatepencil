import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { WorkspaceTerms } from "@/lib/institution/workspace-terms";

/** A report card is worded for the institution that issues it. */
function ReportCardLayout({ children }: { children: ReactNode }) {
  return <WorkspaceTerms>{children}</WorkspaceTerms>;
}

export const Route = createFileRoute("/report-card")({
  component: () => (
    <ReportCardLayout>
      <Outlet />
    </ReportCardLayout>
  ),
});
