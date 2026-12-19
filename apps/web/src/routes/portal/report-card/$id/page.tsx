import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { ReportCardSheets } from "../../../report-card/_components/report-card-sheet";
import { loadReportCard } from "../../_lib/load";

/** A report card the school has shared for one of the parent's children, set out to print. */
async function PortalReportCardPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ year?: string; term?: string; print?: string }>;
}) {
  const [{ id }, { year, term, print }] = await Promise.all([params, searchParams]);
  const card = await loadReportCard(id, { yearId: year ?? "", termId: term ?? "" });
  if (!card) notFound();

  return (
    <ReportCardSheets
      cards={[card]}
      autoPrint={print === "1"}
      back={{ href: `/portal/children/${id}/results`, label: "Results" }}
    />
  );
}

export const Route = createFileRoute("/portal/report-card/$id/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(PortalReportCardPage, { params, search: deps }),
  component: PageOutput,
});
