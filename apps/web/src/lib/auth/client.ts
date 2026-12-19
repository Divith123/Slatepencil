import { forgetSession } from "./session";
import { createAuthClient } from "better-auth/react";
import { emailOTPClient, twoFactorClient } from "better-auth/client/plugins";
import { passkeyClient } from "@better-auth/passkey/client";
import { ssoClient } from "@better-auth/sso/client";

export const authClient = createAuthClient({
  baseURL: window.location.origin,
  // The session cookie is set on the API origin, so every request has to carry it.
  fetchOptions: {
    credentials: "include",
    // Signing in, up or out changes who is asking: what was remembered about the last person goes.
    onSuccess: (context) => {
      if (context.request.method !== "GET") forgetSession();
    },
  },
  plugins: [twoFactorClient(), emailOTPClient(), passkeyClient(), ssoClient()],
});
