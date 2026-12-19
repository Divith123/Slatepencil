/* A capability is never a single boolean. The OS decides whether and when a native feature runs, so
   the app reports where it really is and never promises more. */
export type CapabilityState =
  | "not_supported"
  | "permission_denied"
  | "foreground_only"
  | "scheduled"
  | "active"
  | "suspended"
  | "system_throttled"
  | "terminated";

export interface PermissionFacts {
  /** The device has the hardware or OS feature at all. */
  supported: boolean;
  /** The person allowed it, at all. */
  granted: boolean;
  /** The person allowed it only while the app is in use. */
  whenInUseOnly: boolean;
  /** The OS has a task for it waiting to run. */
  taskScheduled: boolean;
  /** It is doing its work now. */
  running: boolean;
  /** The OS lowered it: low power, battery optimisation, or a restricted background setting. */
  throttled: boolean;
  /** The OS ended it and nothing has started it since (a force quit, a reboot). */
  ended: boolean;
}

export function capabilityState(facts: PermissionFacts): CapabilityState {
  if (!facts.supported) return "not_supported";
  if (!facts.granted) return "permission_denied";
  if (facts.ended) return "terminated";
  if (facts.throttled) return "system_throttled";
  if (facts.running) return facts.whenInUseOnly ? "foreground_only" : "active";
  if (facts.taskScheduled) return facts.whenInUseOnly ? "foreground_only" : "scheduled";
  return facts.whenInUseOnly ? "foreground_only" : "suspended";
}

/** What to tell the person; it never promises tracking after the app is closed. */
export const STATE_COPY: Record<CapabilityState, string> = {
  not_supported: "This device cannot do that.",
  permission_denied: "Allow it in Settings to use this.",
  foreground_only: "Works only while Slatepencil is open.",
  scheduled: "The system will run this when it can. It may be delayed.",
  active: "Running now.",
  suspended: "Paused. It resumes when you open Slatepencil.",
  system_throttled: "The system is limiting this to save battery.",
  terminated: "Stopped. Open Slatepencil to start it again.",
};
