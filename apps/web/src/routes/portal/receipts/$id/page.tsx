import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { ReceiptSheet } from "../../../receipts/_components/receipt-sheet";
import { loadReceipt } from "../../_lib/load";

/** A receipt the school issued for one of the parent's children, set out to print. */
async function PortalReceiptPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ print?: string }>;
}) {
  const [{ id }, { print }] = await Promise.all([params, searchParams]);
  const receipt = await loadReceipt(id);
  if (!receipt) notFound();

  return (
    <ReceiptSheet
      receipt={receipt}
      autoPrint={print === "1"}
      back={
        receipt.studentId
          ? { href: `/portal/children/${receipt.studentId}/fees`, label: "Fees" }
          : { href: "/portal", label: "Home" }
      }
    />
  );
}

export const Route = createFileRoute("/portal/receipts/$id/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(PortalReceiptPage, { params, search: deps }),
  component: PageOutput,
});
