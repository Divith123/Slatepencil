import { useRouter } from "@/lib/nav";
import { useEffect, type ReactNode } from "react";

import {
  Avatar,
  MOBILE_MEDIA_QUERY,
  MOBILE_NAVIGATION_BAR_CLEARANCE,
  NavigationDrawerHeader,
} from "@repo/ui";

import { ACCOUNT_MENU_WIDTH, AccountMenu } from "../../../_components/layout/account-menu";
import { PageTourButton } from "../../../_components/layout/page-tour-button";
import { Sidebar } from "./sidebar";

/**
 * The phone home page: the workspace menu above the navigation, which on a phone is a page
 * rather than a drawer. Wider screens have the drawer, so they go straight to the dashboard.
 */
export function MobileHome({
  workspaceName,
  logoUrl,
  children,
}: {
  workspaceName?: string;
  logoUrl?: string | null;
  /** The person's Today, drawn by the home page above the navigation. */
  children?: ReactNode;
}) {
  const router = useRouter();

  useEffect(() => {
    if (!window.matchMedia(MOBILE_MEDIA_QUERY).matches) {
      router.replace("/dashboard");
    }
  }, [router]);

  return (
    <div
      data-tour="navigation"
      className={
        "slatepencil-d_flex slatepencil-h_100% slatepencil-min-h_0px slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_4 slatepencil-ov-y_auto slatepencil-px_5 slatepencil-pt_2 slatepencil-pb_4"
      }
      style={{ paddingBlockEnd: MOBILE_NAVIGATION_BAR_CLEARANCE }}
    >
      <NavigationDrawerHeader
        actions={<PageTourButton />}
        border="none"
        icon={<Avatar src={logoUrl ?? undefined} name={workspaceName} />}
        title={workspaceName}
        menu={<AccountMenu workspaceName={workspaceName} logoUrl={logoUrl} />}
        menuWidth={ACCOUNT_MENU_WIDTH}
      />
      {/* FUTURE(spec 11.1): Today also holds the next class and what waits on others; both need
          the timetable and workflow projections. The list below is the complete navigation. */}
      {children}
      <Sidebar />
    </div>
  );
}
