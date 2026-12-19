import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute, Outlet } from "@tanstack/react-router";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

import { FeesTabs } from "./_components/fees-tabs";

/** The frame of the Fees module: only people who may see fees get in; the tabs stay while the section changes. */
export const Route = createFileRoute("/_workspace/fees")({
  loader: () => requireModule("fees.view"),
  component: FeesLayout,
});

function FeesLayout() {
  return (
    <ModuleFrame header={<FeesTabs />}>
      <Outlet />
    </ModuleFrame>
  );
}
