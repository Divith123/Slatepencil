import { expoClient } from "@better-auth/expo/client";
import { createAuthClient } from "better-auth/react";
import * as SecureStore from "expo-secure-store";

import { API_URL, APP_SCHEME } from "@/config";

/* Sign-in stays with better-auth (ONE Account OIDC is deferred); the session cookie it issues is kept
   in the OS key store and sent to the Rust API, which only recognises that cookie. */
export const authClient = createAuthClient({
  baseURL: API_URL,
  plugins: [expoClient({ scheme: APP_SCHEME, storagePrefix: "slatepencil", storage: SecureStore })],
});
