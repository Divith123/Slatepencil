import { Button, ErrorState, IconAlertTriangle, TintedIconTile } from "@repo/ui";

function WorkspaceErrorState({ onRetry }: { onRetry: () => void }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center slatepencil-p_6"
      }
    >
      <ErrorState.Root>
        <TintedIconTile
          color="red"
          icon={<IconAlertTriangle size={28} />}
          className={"slatepencil-w_64px slatepencil-h_64px slatepencil-bdr_xl"}
        />
        <ErrorState.Content>
          <ErrorState.Title>This page could not be loaded</ErrorState.Title>
          <ErrorState.Description>
            Check your connection and try again. If it keeps happening, the rest of Slatepencil is
            still available from the menu.
          </ErrorState.Description>
        </ErrorState.Content>
        <Button onClick={onRetry} color="danger">
          Try again
        </Button>
      </ErrorState.Root>
    </div>
  );
}

export function WorkspaceUnavailable() {
  return <WorkspaceErrorState onRetry={() => window.location.reload()} />;
}

/**
 * Where a screen of the workspace ends up when it throws while it loads (the API unreachable, a
 * reply it did not expect). It sits inside the workspace layout, so the navigation stays and the rest
 * of the product is still reachable; "Try again" asks the server for the screen once more.
 */
export default function WorkspaceError({ retry }: { error: unknown; retry: () => void }) {
  return <WorkspaceErrorState onRetry={retry} />;
}
