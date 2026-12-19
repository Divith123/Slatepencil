import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { notFound } from "@/lib/nav";

import { FormAnswer } from "../../../../_components/forms/form-answer";
import { loadForm } from "../../../../_lib/load";

/** One form for one child: what it is for, its questions, and a way to answer or take consent back. */
async function PortalFormPage({
  params,
}: {
  params: Promise<{ formId: string; childId: string }>;
}) {
  const { formId, childId } = await params;
  const form = await loadForm(formId, childId);
  if (!form) notFound();
  return <FormAnswer initial={form} />;
}

export const Route = createFileRoute("/portal/_shell/forms/$formId/$childId/")({
  loader: ({ params }) => loadPage(PortalFormPage, { params }),
  component: PageOutput,
});
