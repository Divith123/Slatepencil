import { useSyncExternalStore } from "react";

import { getUserDevice } from "./getUserDevice";

// The device never changes while the page is open, so there is nothing to subscribe to.
const subscribe = () => () => undefined;
const getServerSnapshot = () => "unknown" as const;

/**
 * The device the page runs on, for rendering. The server cannot know it, so the server's render
 * and the first one in the browser both say "unknown" and agree; the real device follows at once.
 */
export const useUserDevice = () =>
  useSyncExternalStore(subscribe, getUserDevice, getServerSnapshot);
