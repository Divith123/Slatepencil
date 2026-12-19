import { createContext, use, useLayoutEffect, type ReactNode } from "react";

import { setShownWorkspace } from "../api/client";

/** One institution the signed-in person belongs to, as the switcher lists it. */
export interface WorkspaceChoice {
  workspaceId: string;
  name: string;
  type: string;
  institutionKind: string;
  countryCode: string;
  logo: string | null;
  role: string;
  roleLabel: string;
  /** The one they are working in right now. */
  active: boolean;
}

const WorkspacesContext = createContext<readonly WorkspaceChoice[]>([]);

/** Tells everything below which institutions the person belongs to, so the menu can offer to switch. */
export function WorkspacesProvider({
  workspaces,
  children,
}: {
  workspaces: readonly WorkspaceChoice[];
  children: ReactNode;
}) {
  const shown = workspaces.find((item) => item.active)?.workspaceId ?? null;
  // Before any effect of the page below runs, so even its first call says what it is showing.
  useLayoutEffect(() => setShownWorkspace(shown), [shown]);
  return <WorkspacesContext value={workspaces}>{children}</WorkspacesContext>;
}

export function useWorkspaces(): readonly WorkspaceChoice[] {
  return use(WorkspacesContext);
}
