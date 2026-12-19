import { Link } from "@/lib/nav";
import { usePathname } from "@/lib/nav";

import {
  IconAnnouncement,
  IconCheckbox,
  IconHome,
  IconMessage,
  IconMortarboard,
  IconTicket,
  NavigationDrawerItem,
  NavigationDrawerSection,
} from "@repo/ui";

import { useTerms } from "@/lib/institution/terms-context";
import { usePortal } from "./portal-context";

/** The portal's navigation: home, the school's notices, requests, and a way into each child. */
export function PortalNav() {
  const pathname = usePathname();
  const { children } = usePortal();
  const terms = useTerms();

  return (
    <nav
      aria-label="Main"
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
    >
      <NavigationDrawerSection>
        <NavigationDrawerItem
          render={<Link href="/portal" />}
          icon={IconHome}
          label="Home"
          active={pathname === "/portal"}
        />
        <NavigationDrawerItem
          render={<Link href="/portal/notices" />}
          icon={IconAnnouncement}
          label={terms.notice.many}
          active={pathname.startsWith("/portal/notices")}
        />
        <NavigationDrawerItem
          render={<Link href="/portal/messages" />}
          icon={IconMessage}
          label="Messages"
          active={pathname.startsWith("/portal/messages")}
        />
        <NavigationDrawerItem
          render={<Link href="/portal/forms" />}
          icon={IconCheckbox}
          label="Forms"
          active={pathname.startsWith("/portal/forms")}
        />
        <NavigationDrawerItem
          render={<Link href="/portal/requests" />}
          icon={IconTicket}
          label="Requests"
          active={pathname.startsWith("/portal/requests")}
        />
      </NavigationDrawerSection>

      {children.length > 0 ? (
        <NavigationDrawerSection title="My children">
          {children.map((child) => (
            <NavigationDrawerItem
              key={child.id}
              render={<Link href={`/portal/children/${child.id}/attendance`} />}
              icon={IconMortarboard}
              label={child.name}
              active={pathname.startsWith(`/portal/children/${child.id}`)}
            />
          ))}
        </NavigationDrawerSection>
      ) : null}
    </nav>
  );
}
