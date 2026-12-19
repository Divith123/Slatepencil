import { Link } from "@/lib/nav";
import { useState } from "react";

import { UPGRADE_URL } from "@/lib/shell/support-links";
import {
  IconArrowUpRightCircle,
  IconSettings,
  NavigationDrawerItem,
  NavigationDrawerSection,
} from "@repo/ui";

import { UpgradeDialog } from "./upgrade-dialog";

/**
 * The foot of the navigation panel: Upgrade and the way into Settings. Upgrade always shows. It goes
 * to the deployment's plans page when one is set (see `.env.example`); without one it says that plans
 * are not published yet.
 */
export function ShellFooter({ settingsActive }: { settingsActive: boolean }) {
  const [upgradeOpen, setUpgradeOpen] = useState(false);

  return (
    <>
      <NavigationDrawerSection title="Admin">
        <NavigationDrawerItem
          icon={IconArrowUpRightCircle}
          label="Upgrade"
          variant="accent"
          onClick={() =>
            UPGRADE_URL
              ? window.open(UPGRADE_URL, "_blank", "noopener,noreferrer")
              : setUpgradeOpen(true)
          }
        />
        <NavigationDrawerItem
          render={<Link href="/settings/profile" />}
          icon={IconSettings}
          label="Settings"
          active={settingsActive}
        />
      </NavigationDrawerSection>
      <UpgradeDialog open={upgradeOpen} onOpenChange={setUpgradeOpen} />
    </>
  );
}
