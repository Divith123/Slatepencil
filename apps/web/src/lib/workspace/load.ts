import { readFromApi } from "../api/read";
import type { WorkspaceChoice } from "./list";

/** The institutions the signed-in person belongs to, the one they are working in marked. */
export const loadWorkspaces = () =>
  readFromApi<WorkspaceChoice[]>(
    "/v1/workspaces",
    (payload) => (payload.workspaces as WorkspaceChoice[]) ?? [],
    [],
  );
