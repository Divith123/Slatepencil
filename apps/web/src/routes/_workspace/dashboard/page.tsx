import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { nowIn } from "@/lib/time/dates";
import { requireReadyWorkspace } from "@/lib/workspace/gate";
import { loadFeeSummary } from "../fees/_lib/load";
import { loadDashboard } from "./_lib/load";
import { HomeView } from "./_components/home-view";
import { DashboardCelebration } from "./_components/dashboard-celebration";
import { loadClasses } from "@/lib/directory/classes";
import { loadMembers } from "@/lib/directory/members";
import { loadStudentCount } from "@/lib/directory/students";

async function DashboardPage() {
  // The readiness check only decides where to send the person; the data does not wait for it. The
  // API refuses anyone who is signed out, so a redirect loses nothing.
  const [{ user, workspace }, classes, members, studentCount, fees, dashboard] = await Promise.all([
    requireReadyWorkspace(),
    loadClasses(),
    loadMembers(),
    loadStudentCount(),
    loadFeeSummary(),
    loadDashboard(),
  ]);

  return (
    <>
      <DashboardCelebration userId={user.id} workspaceId={workspace.id} />
      <HomeView
        userName={user.name}
        workspaceName={workspace.name}
        now={nowIn(workspace.timezone)}
        dashboard={dashboard}
        progress={{
          hasClasses: classes.length > 0,
          hasStudents: studentCount > 0,
          hasFees: fees ? fees.charged > 0 : null,
          hasTeam: members.length > 1,
        }}
      />
    </>
  );
}

export const Route = createFileRoute("/_workspace/dashboard/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(DashboardPage, { params }),
  component: PageOutput,
});
