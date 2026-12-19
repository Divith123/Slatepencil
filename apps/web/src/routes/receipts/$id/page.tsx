import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound, redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadReceipt } from "../../_workspace/fees/_lib/load";
import { ReceiptSheet } from "../_components/receipt-sheet";

/** A receipt on its own page, set out to print. */
async function ReceiptPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ print?: string }>;
}) {
  const [, access, { id }, { print }] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    params,
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "fees.view")) redirect("/dashboard");

  const receipt = await loadReceipt(id);
  if (!receipt) notFound();

  return <ReceiptSheet receipt={receipt} autoPrint={print === "1"} />;
}

export const Route = createFileRoute("/receipts/$id/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ReceiptPage, { params, search: deps }),
  component: PageOutput,
});
