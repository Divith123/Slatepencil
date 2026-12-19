import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadCard, loadCards } from "../_workspace/report-cards/_lib/load";
import { screenHref } from "../_workspace/report-cards/_lib/report-cards-api";
import { ReportCardSheets } from "./_components/report-card-sheet";

/** One student's report card, or every student's in a group, set out to print. */
async function ReportCardPage({
  searchParams,
}: {
  searchParams: Promise<{
    student?: string;
    class?: string;
    year?: string;
    term?: string;
    print?: string;
  }>;
}) {
  const [, access, params] = await Promise.all([
    requireReadyWorkspace(),
    loadAccess(),
    searchParams,
  ]);
  if (!access || !canDo(access.permissions, "exams.view")) redirect("/dashboard");

  const scope = { yearId: params.year ?? "", termId: params.term ?? "" };
  const cards = params.student
    ? await loadCard(params.student, scope).then((card) => (card ? [card] : []))
    : params.class
      ? await loadCards(params.class, scope)
      : [];
  // Back to the group's screen: the one asked for, or the one the student's card is kept under.
  const classId = params.class ?? cards[0]?.student.classId ?? "";

  return (
    <ReportCardSheets
      cards={cards}
      autoPrint={params.print === "1"}
      back={{ href: screenHref(classId, scope), label: "Back" }}
    />
  );
}

export const Route = createFileRoute("/report-card/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ReportCardPage, { params, search: deps }),
  component: PageOutput,
});
