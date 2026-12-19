import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { HomeView } from "../_components/home/home-view";
import { loadOverview } from "../_lib/load";

async function PortalHomePage() {
  const overview = await loadOverview();
  if (!overview) redirect("/dashboard");

  return <HomeView overview={overview} />;
}

export const Route = createFileRoute("/portal/_shell/")({
  loader: ({ params }) => loadPage(PortalHomePage, { params }),
  component: PageOutput,
});
