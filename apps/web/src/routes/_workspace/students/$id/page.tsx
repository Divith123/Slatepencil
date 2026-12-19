import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";

import { redirect } from "@/lib/nav";
import { requireReadyWorkspace } from "@/lib/workspace/gate";

import { StudentRecordPage } from "../_components/record/student-record-page";
import { loadClasses } from "@/lib/directory/classes";

/** One student on a page of their own: details beside the timeline, notes, tasks, files and meetings. */
export const Route = createFileRoute("/_workspace/students/$id/")({
  loader: async () => {
    // The readiness check only decides where to send the person; the data does not wait for it.
    const [, access, classes] = await Promise.all([
      requireReadyWorkspace(),
      loadAccess(),
      loadClasses(),
    ]);
    if (!access || !canDo(access.permissions, "students.view")) redirect("/dashboard");
    return { access, classes };
  },
  component: StudentPage,
});

function StudentPage() {
  const { id } = Route.useParams();
  const { access, classes } = Route.useLoaderData();
  return (
    <StudentRecordPage
      studentId={id}
      classes={classes}
      canEdit={canDo(access.permissions, "students.edit")}
      canDelete={canDo(access.permissions, "students.delete")}
    />
  );
}
