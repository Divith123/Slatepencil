import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { QuestionsTabs } from "./_components/questions-tabs";

/** The frame of the question bank: only people who may see it get in. */
function QuestionsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<QuestionsTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/questions")({
  loader: () => requireModule("questions.view"),
  component: () => (
    <QuestionsLayout>
      <Outlet />
    </QuestionsLayout>
  ),
});
