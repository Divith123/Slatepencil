import { queryClient } from "@/lib/query";

export interface AuthMeta {
  emailPassword: boolean;
  emailOtp: boolean;
  passkey: boolean;
  twoFactor: boolean;
  sso: boolean;
  social: Record<"google" | "apple" | "microsoft", boolean>;
}

/**
 * Password is the only option that always works, so an unreachable API must
 * never hide the sign-in form behind an empty screen.
 */
const FALLBACK: AuthMeta = {
  emailPassword: true,
  emailOtp: false,
  passkey: false,
  twoFactor: false,
  sso: false,
  social: { google: false, apple: false, microsoft: false },
};

const REFRESH_MS = 60_000;

/** Which sign-in options the API offers, held for a minute so the sign-in screens do not each ask. */
export async function getAuthMeta(): Promise<AuthMeta> {
  return queryClient.fetchQuery({
    queryKey: ["auth-meta"],
    staleTime: REFRESH_MS,
    queryFn: async () => {
      try {
        const response = await fetch("/v1/meta/auth", { credentials: "include" });
        if (!response.ok) return FALLBACK;
        return (await response.json()) as AuthMeta;
      } catch {
        return FALLBACK;
      }
    },
  });
}
