import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { WorkspaceTerms } from "@/lib/institution/workspace-terms";

/** A certificate is worded for the institution that issues it. */
function CertificateLayout({ children }: { children: ReactNode }) {
  return <WorkspaceTerms>{children}</WorkspaceTerms>;
}

export const Route = createFileRoute("/certificate")({
  component: () => (
    <CertificateLayout>
      <Outlet />
    </CertificateLayout>
  ),
});
