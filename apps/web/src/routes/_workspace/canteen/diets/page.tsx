import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { DietsView } from "../_components/diets/diets-view";
import { loadDiets } from "../_lib/load";
import { dietRow } from "../_lib/rows";

/** What each student must not eat and the diets they follow. */
async function CanteenDietsPage() {
  const [access, diets] = await Promise.all([loadAccess(), loadDiets()]);
  if (!access || !canDo(access.permissions, "diets.view")) redirect("/canteen");

  return (
    <DietsView
      initial={{ ...diets, diets: diets.diets.map(dietRow) }}
      canEdit={canDo(access.permissions, "diets.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/canteen/diets/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenDietsPage, { params }),
  component: PageOutput,
});
