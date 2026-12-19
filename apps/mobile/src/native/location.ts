import * as Location from "expo-location";

import { capabilityState, type CapabilityState } from "./lifecycle";

/** Where location stands right now. Foreground use only: nothing here tracks in the background. */
export async function locationState(): Promise<CapabilityState> {
  const permission = await Location.getForegroundPermissionsAsync();
  return capabilityState({
    supported: await Location.hasServicesEnabledAsync(),
    granted: permission.granted,
    whenInUseOnly: true,
    taskScheduled: false,
    running: false,
    throttled: false,
    ended: false,
  });
}
