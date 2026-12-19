import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";

import { redirect } from "@/lib/nav";
import { str } from "@/lib/route";
import { requireReadyWorkspace } from "@/lib/workspace/gate";

import { StudentsView } from "./_components/list/students-view";
import { loadClasses } from "@/lib/directory/classes";
import { loadStudents } from "@/lib/directory/students";

export const Route = createFileRoute("/_workspace/students/")({
  validateSearch: (raw: Record<string, unknown>) => ({
    open: str(raw.open),
    import: str(raw.import),
  }),
  loader: async () => {
    // The readiness check only decides where to send the person; the data does not wait for it.
    const [, access, classes, initial] = await Promise.all([
      requireReadyWorkspace(),
      loadAccess(),
      loadClasses(),
      loadStudents(),
    ]);
    if (!access || !canDo(access.permissions, "students.view")) redirect("/dashboard");
    return { access, classes, initial };
  },
  component: StudentsPage,
});

function StudentsPage() {
  const { access, classes, initial } = Route.useLoaderData();
  const { open, import: importFlag } = Route.useSearch();
  return (
    <StudentsView
      initial={initial}
      classes={classes}
      canEdit={canDo(access.permissions, "students.edit")}
      canDelete={canDo(access.permissions, "students.delete")}
      initialOpenId={open}
      initialImport={importFlag === "1"}
    />
  );
}
