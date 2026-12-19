import { createFileRoute } from "@tanstack/react-router";
import { loadLayout, PageOutput } from "@/lib/route/page";
import type { ReactNode } from "react";
import { requireReadyWorkspace } from "@/lib/workspace/gate";

/** Gate for the assistant: it belongs to a workspace that has finished setting up. */
async function AiLayout({ children }: { children: ReactNode }) {
  await requireReadyWorkspace();

  return children;
}

export const Route = createFileRoute("/_workspace/ai")({
  loader: ({ params }) => loadLayout(AiLayout, { params }),
  component: PageOutput,
});
