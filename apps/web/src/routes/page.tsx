import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";
import { getSessionUser } from "@/lib/auth/session";

async function Home() {
  const user = await getSessionUser();
  redirect(user ? "/dashboard" : "/login");
}

export const Route = createFileRoute("/")({
  loader: ({ params }) => loadPage(Home, { params }),
  component: PageOutput,
});
