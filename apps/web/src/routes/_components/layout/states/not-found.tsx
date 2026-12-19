import { EmptyList } from "../../lists/states/empty-list";

/**
 * Where an address that goes nowhere ends. The way back is the front door, which sends someone who
 * is signed in to their own home and everyone else to sign in, so the page need not know who asks.
 */
export function NotFound() {
  return (
    <div
      className={"slatepencil-d_flex slatepencil-min-h_100vh slatepencil-bg-c_background.primary"}
    >
      <EmptyList
        mascot="astronaut"
        title="Page not found"
        description="That address does not lead anywhere. It may have moved, or been typed wrong."
        actions={[{ label: "Back to home", href: "/" }]}
      />
    </div>
  );
}
