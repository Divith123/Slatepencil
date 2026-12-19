import { createFileRoute } from "@tanstack/react-router";

import { CreditsPage } from "./_components/credits-page";

/** Anyone may read the credits, signed in or not, so the page stands on its own. */
function CreditsRoute() {
  return <CreditsPage />;
}

export const Route = createFileRoute("/credits/")({
  head: () => ({ meta: [{ title: "Open-source credits - Slatepencil" }] }),
  component: CreditsRoute,
});
