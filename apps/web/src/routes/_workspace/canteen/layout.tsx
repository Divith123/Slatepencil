import { useSuspenseQuery } from "@tanstack/react-query";
import { createFileRoute, Outlet } from "@tanstack/react-router";

import { CurrencyProvider } from "@/lib/format/currency-context";
import { workspaceQuery } from "@/lib/workspace/current";
import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";

import { CanteenTabs } from "./_components/canteen-tabs";

/**
 * The frame of the canteen: only people who may see it get in, the tabs stay while the section
 * changes, and every amount below is written in the currency the institution bills in.
 */
function CanteenLayout() {
  const { data: workspace } = useSuspenseQuery(workspaceQuery);
  return (
    <ModuleFrame header={<CanteenTabs />}>
      <CurrencyProvider currency={workspace?.currency ?? "INR"}>
        <Outlet />
      </CurrencyProvider>
    </ModuleFrame>
  );
}

export const Route = createFileRoute("/_workspace/canteen")({
  loader: () => requireModule("canteen.view"),
  component: CanteenLayout,
});
