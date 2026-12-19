import { Link } from "@/lib/nav";
import { usePathname, useRouter } from "@/lib/nav";
import type { CSSProperties, ReactNode } from "react";

import {
  Avatar,
  IconAnnouncement,
  IconChevronLeft,
  IconHome,
  IconMortarboard,
  IconTicket,
  IconMessage,
  IconCheckbox,
  LightIconButton,
  MOBILE_NAVIGATION_BAR_CLEARANCE,
  MobileNavigationBar,
  NavigationDrawer,
  NavigationDrawerCollapseButton,
  NavigationDrawerHeader,
  PageBody,
  PageHeader,
  useIsMobile,
  type IconComponent,
} from "@repo/ui";

import type { Terms } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useNavigationState } from "@/lib/navigation/state";
import { ACCOUNT_MENU_WIDTH, AccountMenu } from "../../../_components/layout/account-menu";
import type { Me } from "../../_lib/types";
import { PageTourButton } from "../../../_components/layout/page-tour-button";
import { PortalNav } from "./portal-nav";
import { PortalProvider } from "./portal-context";

function pageOf(pathname: string, me: Me, terms: Terms): { title: string; icon: IconComponent } {
  if (pathname.startsWith("/portal/notices")) {
    return { title: terms.notice.many, icon: IconAnnouncement };
  }
  if (pathname.startsWith("/portal/messages")) return { title: "Messages", icon: IconMessage };
  if (pathname.startsWith("/portal/forms")) return { title: "Forms", icon: IconCheckbox };
  if (pathname.startsWith("/portal/requests")) return { title: "Requests", icon: IconTicket };
  const child = me.children.find((item) => pathname.startsWith(`/portal/children/${item.id}`));
  if (child) return { title: child.name, icon: IconMortarboard };
  return { title: "Home", icon: IconHome };
}

/**
 * The frame every portal page sits in: the school's navigation on a wide screen, the floating bar
 * on a phone. It holds nothing about fees, attendance or lessons; the pages bring those.
 */
export function PortalShell({ me, children }: { me: Me; children: ReactNode }) {
  const pathname = usePathname();
  const router = useRouter();
  const isMobile = useIsMobile();
  const { expanded, setExpanded, width, setWidth } = useNavigationState();
  const terms = useTerms();
  const page = pageOf(pathname, me, terms);
  const atHome = pathname === "/portal";

  return (
    <PortalProvider me={me}>
      <div
        className={
          "slatepencil-pos_relative slatepencil-d_flex slatepencil-h_100dvh slatepencil-w_100% slatepencil-ov_hidden slatepencil-bg-c_grayScale.gray3"
        }
        style={
          {
            "--tw-side-panel-bottom-inset": isMobile ? MOBILE_NAVIGATION_BAR_CLEARANCE : undefined,
          } as CSSProperties
        }
      >
        {isMobile ? null : (
          <NavigationDrawer
            data-tour="navigation"
            expanded={expanded}
            onExpandedChange={setExpanded}
            width={width}
            onWidthChange={setWidth}
            header={
              <NavigationDrawerHeader
                icon={<Avatar src={me.school.logo ?? undefined} name={me.school.name} />}
                title={me.school.name}
                menuWidth={ACCOUNT_MENU_WIDTH}
                menu={
                  <AccountMenu
                    workspaceName={me.school.name}
                    logoUrl={me.school.logo}
                    withSettings={false}
                  />
                }
                actions={<NavigationDrawerCollapseButton onClick={() => setExpanded(false)} />}
              />
            }
          >
            <PortalNav />
          </NavigationDrawer>
        )}
        <PageBody>
          <PageHeader
            title={page.title}
            icon={page.icon}
            start={
              isMobile && !atHome ? (
                <LightIconButton
                  size="sm"
                  aria-label="Back to home"
                  render={<Link href="/portal" />}
                >
                  <IconChevronLeft />
                </LightIconButton>
              ) : expanded || isMobile ? undefined : (
                <NavigationDrawerCollapseButton action="expand" onClick={() => setExpanded(true)} />
              )
            }
          >
            <PageTourButton />
          </PageHeader>
          <div
            data-tour="content"
            className={
              "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov-y_auto"
            }
            style={{ paddingBlockEnd: isMobile ? MOBILE_NAVIGATION_BAR_CLEARANCE : undefined }}
          >
            {children}
          </div>
        </PageBody>
        {isMobile ? (
          <MobileNavigationBar
            data-tour="navigation"
            resetKey={pathname}
            activeItem={
              pathname.startsWith("/portal/notices")
                ? "notices"
                : pathname.startsWith("/portal/messages")
                  ? "messages"
                  : pathname.startsWith("/portal/forms")
                    ? "forms"
                    : pathname.startsWith("/portal/requests")
                      ? "requests"
                      : atHome
                        ? "home"
                        : undefined
            }
            items={[
              {
                name: "home",
                label: "Home",
                icon: IconHome,
                onClick: () => router.push("/portal"),
              },
              {
                name: "notices",
                label: terms.notice.many,
                icon: IconAnnouncement,
                onClick: () => router.push("/portal/notices"),
              },
              {
                name: "messages",
                label: "Messages",
                icon: IconMessage,
                onClick: () => router.push("/portal/messages"),
              },
              {
                name: "forms",
                label: "Forms",
                icon: IconCheckbox,
                onClick: () => router.push("/portal/forms"),
              },
              {
                name: "requests",
                label: "Requests",
                icon: IconTicket,
                onClick: () => router.push("/portal/requests"),
              },
            ]}
          />
        ) : null}
      </div>
    </PortalProvider>
  );
}
