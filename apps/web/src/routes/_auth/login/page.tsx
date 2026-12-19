import { createFileRoute } from "@tanstack/react-router";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { getAuthMeta } from "@/lib/auth/meta";
import { getSessionUser } from "@/lib/auth/session";
import { SignInCard } from "./_components/sign-in-card";

async function LoginPage() {
  // A valid session never lands on a password prompt: whatever bounced the
  // user here, they are already signed in.
  const [user, meta] = await Promise.all([getSessionUser(), getAuthMeta()]);
  if (user) redirect("/");

  return <SignInCard meta={meta} />;
}

export const Route = createFileRoute("/_auth/login/")({
  loader: ({ params }) => loadPage(LoginPage, { params }),
  component: PageOutput,
});
