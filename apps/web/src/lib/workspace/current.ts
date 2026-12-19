import { queryOptions } from "@tanstack/react-query";

import { queryClient } from "@/lib/query";

import { getFromApi } from "../api/client";

export interface WorkspaceSummary {
  id: string;
  name: string;
  countryCode: string;
  currency: string;
  timezone: string;
  planId: string;
  billingCycle: string;
  /** import | migration | scratch; null until the setup screen is answered. */
  setupSource?: string | null;
  [key: string]: unknown;
}

const WORKSPACE_TTL_MS = 30_000;

async function fetchWorkspace(): Promise<WorkspaceSummary | null> {
  return (
    (await getFromApi<WorkspaceSummary | null>(
      "/v1/onboarding",
      (payload) => (payload as { workspace?: WorkspaceSummary | null } | null)?.workspace ?? null,
      null,
    )) ?? null
  );
}

export const workspaceQuery = queryOptions({
  queryKey: ["workspace"],
  queryFn: fetchWorkspace,
  staleTime: WORKSPACE_TTL_MS,
});

/** The institution logo saved during onboarding, or null when none was uploaded. */
export function getWorkspaceLogo(workspace: WorkspaceSummary | null): string | null {
  const branding = workspace?.branding as { institutionLogo?: unknown } | undefined;
  const logo = branding?.institutionLogo;
  return typeof logo === "string" && logo.length > 0 ? logo : null;
}

/**
 * The saved workspace for the signed-in user, or null when onboarding was never finished. Only an
 * answered setup is held: a pre-choice row would keep steering the admin back to the setup screen
 * after they pick a path.
 */
export async function getWorkspace(): Promise<WorkspaceSummary | null> {
  const found = await queryClient.fetchQuery(workspaceQuery);
  if (!found?.setupSource) queryClient.removeQueries({ queryKey: workspaceQuery.queryKey });
  return found;
}

/** Call after onboarding or a workspace change, so the next read asks again. */
export function forgetWorkspace(): void {
  queryClient.removeQueries({ queryKey: ["workspace"] });
}
