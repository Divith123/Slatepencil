const pendingKey = (userId: string) => `slatepencil-first-institution-pending-v1:${userId}`;
const shownKey = (userId: string) => `slatepencil-first-institution-shown-v1:${userId}`;

export function rememberOnboardingCelebration(
  userId: string,
  workspaceId: string,
  mode: "first" | "add",
) {
  if (mode !== "first") return;
  try {
    if (localStorage.getItem(shownKey(userId)) !== "1") {
      sessionStorage.setItem(pendingKey(userId), workspaceId);
    }
  } catch {
    // Blocked storage must not interrupt onboarding or cause repeat celebrations.
  }
}

export function takeOnboardingCelebration(userId: string, workspaceId: string): boolean {
  try {
    if (sessionStorage.getItem(pendingKey(userId)) !== workspaceId) return false;
    sessionStorage.removeItem(pendingKey(userId));
    if (localStorage.getItem(shownKey(userId)) === "1") return false;
    localStorage.setItem(shownKey(userId), "1");
    return true;
  } catch {
    return false;
  }
}
