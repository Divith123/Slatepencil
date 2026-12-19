import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { CardSheet } from "./_components/card-sheet";

const MOST = 24;
const ID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;

/** Cards set out to print, on a page of their own. Only those who issue cards may print them. */
async function CardsPrintPage({ searchParams }: { searchParams: Promise<{ ids?: string }> }) {
  const [, access, { ids }] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "cards.edit")) redirect("/cards");

  const wanted = [...new Set((ids ?? "").split(",").filter((one) => ID.test(one)))].slice(0, MOST);
  if (wanted.length === 0) redirect("/cards");

  return <CardSheet ids={wanted} />;
}

export const Route = createFileRoute("/cards-print/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(CardsPrintPage, { params, search: deps }),
  component: PageOutput,
});
