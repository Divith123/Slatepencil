import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { TimetableView } from "../../../../_components/child/timetable-view";
import { loadTimetable } from "../../../../_lib/load";

async function ChildTimetablePage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await loadTimetable(id);
  if (!data) notFound();

  return <TimetableView data={data} />;
}

export const Route = createFileRoute("/portal/_shell/children/$id/timetable/")({
  loader: ({ params }) => loadPage(ChildTimetablePage, { params }),
  component: PageOutput,
});
