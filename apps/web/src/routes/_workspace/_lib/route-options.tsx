import WorkspaceError from "../error";

/** What every screen inside the workspace shell shares: its error screen. */
export const workspaceScreen = {
  errorComponent: ({ error, reset }: { error: unknown; reset: () => void }) => (
    <WorkspaceError error={error} retry={reset} />
  ),
};
