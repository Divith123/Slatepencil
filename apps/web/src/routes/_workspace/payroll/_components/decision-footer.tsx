import { Button, SidePanel } from "@repo/ui";

export function DecisionFooter({
  busy,
  onTakeBack,
  onDecide,
}: {
  busy: boolean;
  onTakeBack: () => void;
  onDecide: (decision: "approved" | "rejected") => void;
}) {
  return (
    <SidePanel.Footer>
      <Button disabled={busy} onClick={onTakeBack}>
        Take back
      </Button>
      <Button disabled={busy} color="danger" onClick={() => onDecide("rejected")}>
        Decline
      </Button>
      <Button loading={busy} variant="solid" color="accent" onClick={() => onDecide("approved")}>
        Approve
      </Button>
    </SidePanel.Footer>
  );
}
