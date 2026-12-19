import { queryClient } from "@/lib/query";

import { getFromApi } from "../api/client";

export interface SessionUser {
  id: string;
  name: string;
  email: string;
  emailVerified: boolean;
  image?: string | null;
  twoFactorEnabled?: boolean;
}

const SESSION_TTL_MS = 30_000;

/** Who is signed in, or null. Held briefly so the layout and the page do not both ask. */
export async function getSessionUser(): Promise<SessionUser | null> {
  const user = await queryClient.fetchQuery({
    queryKey: ["session"],
    staleTime: SESSION_TTL_MS,
    queryFn: async () =>
      (await getFromApi<SessionUser | null>(
        "/api/auth/get-session",
        (payload) => (payload as { user?: SessionUser | null } | null)?.user ?? null,
        null,
      )) ?? null,
  });
  // A signed-out answer is not kept: whoever signs in next must be seen at once.
  if (user === null) forgetSession();
  return user;
}

/** Call after signing in or out, so the next read asks again. */
export function forgetSession(): void {
  queryClient.removeQueries({ queryKey: ["session"] });
}
