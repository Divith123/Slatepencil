import { redirect } from "@/lib/nav";

import { getSessionUser } from "../auth/session";
import { getWorkspace } from "./current";

/**
 * The signed-in user and their workspace, once setup is finished. Anyone who is not there yet
 * is sent to the screen that gets them there: sign in, onboarding, or the setup question.
 */
export async function requireReadyWorkspace() {
  const [user, workspace] = await Promise.all([getSessionUser(), getWorkspace()]);
  if (!user) redirect("/login");
  if (!workspace) redirect("/onboarding");
  // Classes and students are what the setup screen is about to establish, so the rest of the
  // product stays out of reach until the admin has answered it.
  if (!workspace.setupSource) redirect("/setup");

  return { user, workspace };
}
