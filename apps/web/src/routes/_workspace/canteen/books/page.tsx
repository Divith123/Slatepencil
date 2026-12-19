import { canDo, loadAccess } from "@/lib/auth/permissions";
import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { BooksView } from "../_components/books-view";
import { loadBooks } from "../_lib/load";

/** The day book: what moved in the wallets, and whether the books agree. */
async function CanteenBooksPage() {
  const [access, books] = await Promise.all([loadAccess(), loadBooks()]);
  if (!access || !canDo(access.permissions, "wallets.view")) redirect("/canteen");

  return <BooksView initial={books} />;
}

export const Route = createFileRoute("/_workspace/canteen/books/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(CanteenBooksPage, { params }),
  component: PageOutput,
});
