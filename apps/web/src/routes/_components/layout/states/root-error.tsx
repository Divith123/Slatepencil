import { Button, ErrorState, IconAlertTriangle, TintedIconTile } from "@repo/ui";

/**
 * The last place an unexpected failure can land outside the workspace (sign-in, onboarding, the
 * family portal). Without it a thrown error ends in the framework's blank error page.
 */
export function RootError({ retry }: { error: unknown; retry: () => void }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_100vh slatepencil-ai_center slatepencil-jc_center slatepencil-bg-c_background.primary slatepencil-p_6"
      }
    >
      <ErrorState.Root>
        <TintedIconTile
          color="red"
          icon={<IconAlertTriangle size={28} />}
          className={"slatepencil-w_64px slatepencil-h_64px slatepencil-bdr_xl"}
        />
        <ErrorState.Content>
          <ErrorState.Title>Something went wrong</ErrorState.Title>
          <ErrorState.Description>
            The page could not be shown. Try again in a moment.
          </ErrorState.Description>
        </ErrorState.Content>
        <Button onClick={retry} color="danger">
          Try again
        </Button>
      </ErrorState.Root>
    </div>
  );
}
