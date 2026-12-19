import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { ActivateCard } from "../_components/activate-card";

async function InvitePage({ params }: { params: Promise<{ token: string }> }) {
  const { token } = await params;
  return <ActivateCard token={token} />;
}

export const Route = createFileRoute("/_auth/invite/$token/")({
  loader: ({ params }) => loadPage(InvitePage, { params }),
  component: PageOutput,
});
