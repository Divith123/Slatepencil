import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { BooksView } from "./_components/books/books-view";
import { loadBooks } from "./_lib/load";

/** The library catalogue: every title on the shelf. */
async function LibraryPage() {
  const [access, books] = await Promise.all([loadAccess(), loadBooks()]);
  if (!access || !canDo(access.permissions, "library.view")) redirect("/dashboard");

  return (
    <BooksView
      initial={books}
      canWrite={canDo(access.permissions, "library.edit")}
      canDelete={canDo(access.permissions, "library.delete")}
    />
  );
}

export const Route = createFileRoute("/_workspace/library/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(LibraryPage, { params }),
  component: PageOutput,
});
