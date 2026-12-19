import { createFileRoute } from "@tanstack/react-router";
import { anySearch, loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { AttendanceView } from "../../../../_components/child/attendance-view";
import { loadAttendance } from "../../../../_lib/load";

async function ChildAttendancePage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ month?: string }>;
}) {
  const [{ id }, { month }] = await Promise.all([params, searchParams]);
  const data = await loadAttendance(id, month);
  if (!data) notFound();

  return <AttendanceView data={data} />;
}

export const Route = createFileRoute("/portal/_shell/children/$id/attendance/")({
  validateSearch: anySearch,
  loaderDeps: ({ search }) => search,
  loader: ({ params, deps }) => loadPage(ChildAttendancePage, { params, search: deps }),
  component: PageOutput,
});
