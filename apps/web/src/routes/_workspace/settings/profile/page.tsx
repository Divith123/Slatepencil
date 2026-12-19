import { createFileRoute } from "@tanstack/react-router";
import { workspaceScreen } from "@/routes/_workspace/_lib/route-options";
import { loadPage, PageOutput } from "@/lib/route/page";
import { redirect } from "@/lib/nav";

import { readFromApi } from "@/lib/api/read";
import { getSessionUser } from "@/lib/auth/session";
import { ProfileView } from "./_components/profile-view";
import type { Profile } from "./_lib/types";

/**
 * A person's own account. It belongs to them, not to any institution, so the page is the same
 * whichever one they are working in; the server decides what closing it allows.
 */
async function ProfilePage() {
  const [user, profile] = await Promise.all([
    getSessionUser(),
    readFromApi<Profile | null>("/v1/profile", (payload) => payload as unknown as Profile, null),
  ]);
  if (!user) redirect("/login");

  return (
    <ProfileView
      initial={
        profile ?? {
          id: user.id,
          name: user.name,
          email: user.email,
          image: user.image ?? null,
          theme: "system",
          twoFactorEnabled: Boolean(user.twoFactorEnabled),
          hasPassword: true,
        }
      }
    />
  );
}

export const Route = createFileRoute("/_workspace/settings/profile/")({
  ...workspaceScreen,
  loader: ({ params }) => loadPage(ProfilePage, { params }),
  component: PageOutput,
});
