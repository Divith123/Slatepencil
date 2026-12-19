import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { AppointmentsView } from "../_components/appointments/appointments-view";
import { loadAppointments } from "../_lib/load";

/** The visits planned for today, and a way to plan more. */
async function GateAppointmentsPage() {
  const [access, appointments] = await Promise.all([loadAccess(), loadAppointments()]);
  if (!access || !canDo(access.permissions, "gate.view")) redirect("/dashboard");

  return (
    <AppointmentsView initial={appointments} canWrite={canDo(access.permissions, "gate.edit")} />
  );
}

export const Route = createFileRoute("/_workspace/gate/appointments/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(GateAppointmentsPage, { params }),
  component: PageOutput,
});
