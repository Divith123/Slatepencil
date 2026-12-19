import { clearReads } from "../api/read";
import { forgetWorkspace } from "./current";
import { callApi, readFailure } from "../api/client";

/** Which institution was last chosen, kept where the server can see it so cached pages know to refetch. */
const MARKER = "slatepencil_ws";

/** Set once this tab itself has chosen another institution, which is about to load. */
let switching = false;

/** Whether this tab is the one that just changed institution, and so is not stale. */
export const isSwitching = (): boolean => switching;

/** The institution the browser last chose, as the cookie holds it; null before any choice. */
export function chosenWorkspace(): string | null {
  const match = document.cookie.match(new RegExp(`(?:^|; )${MARKER}=([^;]*)`));
  return match?.[1] === undefined ? null : decodeURIComponent(match[1]);
}

/**
 * Notes the institution the person is now working in. Pages are drawn on the server from the
 * request's cookies and remembered per cookie for a moment; a changed cookie is what tells them
 * the answer is out of date.
 */
export function rememberActiveWorkspace(workspaceId: string): void {
  switching = true;
  writeChosenWorkspace(workspaceId);
}

/**
 * Tells pages drawn on the server that the institution's details changed. They remember what they
 * drew for a moment, per set of cookies, so a changed cookie is what makes them ask again.
 */
export function noteWorkspaceChanged(): void {
  document.cookie = `slatepencil_wsv=${Date.now()}; path=/; max-age=31536000; samesite=lax`;
}

function writeChosenWorkspace(workspaceId: string): void {
  document.cookie = `${MARKER}=${encodeURIComponent(workspaceId)}; path=/; max-age=31536000; samesite=lax`;
}

/**
 * Makes the browser's choice match the institution a page was just drawn for. Another device may
 * have changed the account's institution since this browser last chose, and a tab that starts
 * from a choice that disagrees with what it shows would think itself stale at once.
 */
export function agreeWithShownWorkspace(workspaceId: string): void {
  if (chosenWorkspace() !== workspaceId) writeChosenWorkspace(workspaceId);
}

/** Works in this institution from now on. */
export async function activateWorkspace(workspaceId: string): Promise<void> {
  const response = await callApi(`/v1/workspaces/${encodeURIComponent(workspaceId)}/activate`, {
    method: "POST",
  });
  if (!response.ok) throw await readFailure(response, "That institution could not be opened.");
  rememberActiveWorkspace(workspaceId);
  forgetWorkspace();
  clearReads();
}
