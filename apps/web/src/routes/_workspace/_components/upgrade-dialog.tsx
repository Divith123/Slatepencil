import { SUPPORT_EMAIL } from "@/lib/shell/support-links";
import { Dialog } from "@repo/ui";

/**
 * What Upgrade says while the deployment has no plans page to send people to. It is not a list of
 * features on the way (that is the roadmap) and it offers no purchase: it says plainly that plans
 * are not published and, if a support address is set, where to ask.
 */
export function UpgradeDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Popup size="compact">
        <Dialog.Header>
          <Dialog.Title>Upgrade</Dialog.Title>
          <Dialog.Description>
            Plans for this workspace are not published yet.
            {SUPPORT_EMAIL ? ` To change your plan, write to ${SUPPORT_EMAIL}.` : ""}
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Footer>
          <Dialog.Close>Close</Dialog.Close>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
