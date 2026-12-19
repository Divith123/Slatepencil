import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

/** The frame of messages: only people who may see them get in. */
function MessagesLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/messages")({
  loader: () => requireModule("messages.view"),
  component: () => (
    <MessagesLayout>
      <Outlet />
    </MessagesLayout>
  ),
});
