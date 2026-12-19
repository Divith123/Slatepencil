import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { StructureView } from "./_components/structure-view";
import { loadFeeItems, loadFeeSummary } from "../_lib/load";
import { loadClasses } from "@/lib/directory/classes";

async function FeeStructurePage() {
  const [access, classes, items, summary] = await Promise.all([
    loadAccess(),
    loadClasses(),
    loadFeeItems(),
    loadFeeSummary(),
  ]);
  if (!access) redirect("/dashboard");

  return (
    <StructureView
      initial={items}
      classes={classes}
      currency={summary?.currency ?? "USD"}
      canEdit={canDo(access.permissions, "fees.edit")}
      canDelete={canDo(access.permissions, "fees.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/fees/structure/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(FeeStructurePage, { params }),
  component: PageOutput,
});
