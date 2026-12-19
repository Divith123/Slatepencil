import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { FormsView } from "../../_components/forms/forms-view";
import { loadForms } from "../../_lib/load";

/** The forms the school asks a parent to answer, one for each child it concerns. */
async function PortalFormsPage() {
  return <FormsView forms={await loadForms()} />;
}

export const Route = createFileRoute("/portal/_shell/forms/")({
  loader: ({ params }) => loadPage(PortalFormsPage, { params }),
  component: PageOutput,
});
