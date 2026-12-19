import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { WorkspaceTerms } from "@/lib/institution/workspace-terms";

/** A question paper is worded for the institution that sets it. */
function QuestionPapersLayout({ children }: { children: ReactNode }) {
  return <WorkspaceTerms>{children}</WorkspaceTerms>;
}

export const Route = createFileRoute("/question-papers")({
  component: () => (
    <QuestionPapersLayout>
      <Outlet />
    </QuestionPapersLayout>
  ),
});
