import Constants from "expo-constants";

import { resolveApiOrigin } from "./api-origin";

export const API_URL = resolveApiOrigin(
  __DEV__,
  Constants.expoConfig?.hostUri,
  process.env.EXPO_PUBLIC_API_URL,
);

/** The URL scheme the sign-in host trusts for the app. */
export const APP_SCHEME = "slatepencil";
