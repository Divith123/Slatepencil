import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

/** A child's address on its own opens the first section. */
async function ChildPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  redirect(`/portal/children/${encodeURIComponent(id)}/attendance`);
}

export const Route = createFileRoute("/portal/_shell/children/$id/")({
  loader: ({ params }) => loadPage(ChildPage, { params }),
  component: PageOutput,
});
