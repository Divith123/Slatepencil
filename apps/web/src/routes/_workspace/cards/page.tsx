import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { CardsView } from "./_components/issued/cards-view";
import { loadCards, loadScansToday } from "./_lib/load";

/** The ID cards: who holds one and where it stands. */
async function CardsPage() {
  const [access, cards, scans] = await Promise.all([loadAccess(), loadCards(), loadScansToday()]);
  if (!access) redirect("/dashboard");
  // Whoever stands at a door and cannot manage cards goes to the scanner.
  if (!canDo(access.permissions, "cards.view")) redirect("/cards/scan");

  return (
    <CardsView
      initial={cards}
      today={scans.day}
      canEdit={canDo(access.permissions, "cards.edit")}
    />
  );
}

export const Route = createFileRoute("/_workspace/cards/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CardsPage, { params }),
  component: PageOutput,
});
