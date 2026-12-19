import * as Notifications from "expo-notifications";
import * as SecureStore from "expo-secure-store";
import { Platform } from "react-native";

import { syncNow } from "@/data";
import { fetchJson } from "@/session/api";

/* Notifications are hints. The token is the OS's native APNs/FCM token (no Expo push relay), the
   payload carries opaque ids, and opening one makes the app sync under its own authority; it never
   performs a privileged action by itself. */

const INSTALLATION_KEY = "slatepencil.installation";

Notifications.setNotificationHandler({
  handleNotification: async () => ({
    shouldShowBanner: true,
    shouldShowList: true,
    shouldPlaySound: false,
    shouldSetBadge: false,
  }),
});

async function installationId(): Promise<string> {
  const stored = await SecureStore.getItemAsync(INSTALLATION_KEY);
  if (stored) return stored;
  const fresh = `install-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`;
  await SecureStore.setItemAsync(INSTALLATION_KEY, fresh);
  return fresh;
}

/** Registers this install's token with the server. A person who declines notifications simply has none. */
export async function registerPush(): Promise<"registered" | "denied" | "unavailable"> {
  try {
    const current = await Notifications.getPermissionsAsync();
    const granted = current.granted || (await Notifications.requestPermissionsAsync()).granted;
    if (!granted) return "denied";
    const token = await Notifications.getDevicePushTokenAsync();
    const response = await fetchJson("/v1/devices/push-token", {
      method: "PUT",
      body: JSON.stringify({
        installationId: await installationId(),
        platform: Platform.OS === "ios" ? "apns" : "fcm",
        token: String(token.data),
      }),
    });
    return response.ok ? "registered" : "unavailable";
  } catch {
    return "unavailable";
  }
}

/** Forgets this install's token on the server, as on sign-out. */
export async function unregisterPush(): Promise<void> {
  try {
    await fetchJson(`/v1/devices/push-token/${encodeURIComponent(await installationId())}`, {
      method: "DELETE",
    });
  } catch {
    // Offline at sign-out: the server stops sending when the membership ends, and the token is replaced on the next sign-in.
  }
}

/** Starts listening: a token that rotated is registered again, a notification that is opened syncs. */
export function listenForPush(): () => void {
  const tokens = Notifications.addPushTokenListener(() => void registerPush());
  const opened = Notifications.addNotificationResponseReceivedListener(() => void syncNow("push"));
  const received = Notifications.addNotificationReceivedListener(() => void syncNow("push"));
  return () => {
    tokens.remove();
    opened.remove();
    received.remove();
  };
}
