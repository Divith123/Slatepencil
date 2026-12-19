import { usePathname, useRouter } from "@/lib/nav";
import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent,
  type ReactNode,
} from "react";

import { useTerms } from "@/lib/institution/terms-context";
import { useNavigationState } from "@/lib/navigation/state";
import { beginNavigation, clickedHref, useEndNavigationOnArrival } from "@/lib/navigation/pending";
import { usePageTitleValue } from "@/lib/shell/page-title";
import { registerPanelSlot } from "@/lib/shell/side-panel";
import {
  Avatar,
  IconHome,
  IconLayoutDashboard,
  MOBILE_NAVIGATION_BAR_CLEARANCE,
  MobileNavigationBar,
  IconComment,
  IconSearch,
  NavigationDrawer,
  NavigationDrawerCollapseButton,
  NavigationDrawerHeader,
  NavigationDrawerModeTransition,
  PageBody,
  Text,
  useIsMobile,
} from "@repo/ui";

import { useAiThreads } from "../ai/_lib/threads-store";
import { ACCOUNT_MENU_WIDTH, AccountMenu } from "../../_components/layout/account-menu";
import { AiNav } from "./navigation/ai-nav";
import { getPage } from "../_lib/nav/page-info";
import { AI_AREA, areaForPath, HOME_AREA, NAV_AREAS, RAIL_AREAS } from "../_lib/nav/areas";
import { useNavWho } from "../_lib/nav/visibility/use-visible-sections";
import { landingHref } from "../_lib/nav/visibility/visible-sections";
import { ADMIN_AREA } from "../_lib/nav/areas/admin";
import type { AreaId } from "../_lib/nav/types";
import { GlobalSearch } from "./global-search";
import { MobileHome } from "./navigation/mobile-home";
import { AreaNav } from "./navigation/area-nav";
import { ShellFooter } from "./shell-footer";
import { ShellRail } from "./navigation/shell-rail";
import type { ShellUser } from "./menus/profile-menu";
import { TopBar } from "./top-bar";

/** Rail order, then Settings, which decides which way the panel slides when the area changes. */
const AREA_ORDER: AreaId[] = [...RAIL_AREAS.map((area) => area.id), AI_AREA.id, ADMIN_AREA.id];

export function DashboardShell({
  children,
  user,
  workspaceName,
  logoUrl,
}: {
  children?: ReactNode;
  user: ShellUser;
  workspaceName?: string;
  logoUrl?: string | null;
}) {
  const pathname = usePathname();
  const router = useRouter();
  const isMobile = useIsMobile();
  const who = useNavWho();
  const pathArea = areaForPath(pathname);
  // Choosing an area with nothing to open yet shows its panel without leaving the page; the choice
  // lapses as soon as the page changes.
  const [picked, setPicked] = useState<{ id: AreaId; path: string } | null>(null);
  const areaId = picked !== null && picked.path === pathname ? picked.id : pathArea;
  // The last page open in each area, so coming back to an area returns to where the person was,
  // provided that page is still one they may open here (spec 4.2).
  const lastPathByArea = useRef(new Map<AreaId, string>());
  useEffect(() => {
    lastPathByArea.current.set(pathArea, pathname);
  }, [pathArea, pathname]);
  const isHomePage = pathname === "/home";
  // On a phone the main navigation is the /home page; only the admin navigation is a drawer.
  const hasDrawer = !isMobile || areaId === "admin";
  const { expanded, setExpanded, width, setWidth } = useNavigationState();
  useEndNavigationOnArrival();
  // A click on a link in the navigation starts the wait at once; the page already on screen stays
  // put, and only a wait that runs long gets a cue.
  const noteClick = (event: MouseEvent<HTMLDivElement>) => {
    const href = clickedHref(event);
    if (href !== null) beginNavigation(href, pathname);
  };
  const { threads } = useAiThreads();
  const openChat = threads.find((thread) => pathname === `/ai/${thread.id}`);
  const recordTitle = usePageTitleValue();
  const terms = useTerms();
  const page = getPage(pathname, openChat?.title || "New chat", recordTitle, terms);
  const [searchOpen, setSearchOpen] = useState(false);

  // Ctrl or Cmd plus K opens the search from anywhere.
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setSearchOpen(true);
      }
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, []);

  /** Where choosing an area leads: the last page open there if it still opens, else its first page. */
  function targetOf(id: AreaId): string | undefined {
    const area = NAV_AREAS.find((candidate) => candidate.id === id);
    const last = lastPathByArea.current.get(id);
    if (id === AI_AREA.id) return last ?? "/ai";
    return area && landingHref(area, who, last);
  }

  function openArea(id: AreaId) {
    if (!expanded) setExpanded(true);
    if (id === areaId) return;
    const target = targetOf(id);
    if (target) router.push(target);
    else setPicked({ id, path: pathname });
  }

  // Hovering or focusing an area warms the page it leads to, so the click has less left to do.
  function prefetchArea(id: AreaId) {
    const target = id === areaId ? undefined : targetOf(id);
    if (target) router.prefetch(target);
  }

  return (
    <div
      className={
        "slatepencil-pos_relative slatepencil-d_flex slatepencil-h_100dvh slatepencil-w_100% slatepencil-ov_hidden slatepencil-bg-c_shell.railBackground"
      }
      // A record panel covers the page on a phone, and the navigation bar floats over it.
      style={
        {
          "--tw-side-panel-bottom-inset": isMobile ? MOBILE_NAVIGATION_BAR_CLEARANCE : undefined,
        } as CSSProperties
      }
    >
      {/* The first stop for the keyboard: past the whole navigation to the page (spec 11.3). */}
      <a
        href="#main-content"
        className={
          "slatepencil-pos_absolute slatepencil-w_1px slatepencil-h_1px slatepencil-p_0 slatepencil-m_-1px slatepencil-ov_hidden slatepencil-cp-path_inset(50%) slatepencil-white-space_nowrap slatepencil-bd-w_0 [&:focus-visible]:slatepencil-pos_absolute [&:focus-visible]:slatepencil-w_auto [&:focus-visible]:slatepencil-h_auto [&:focus-visible]:slatepencil-p_0 [&:focus-visible]:slatepencil-m_0 [&:focus-visible]:slatepencil-ov_visible [&:focus-visible]:slatepencil-cp-path_none [&:focus-visible]:slatepencil-white-space_normal [&:focus-visible]:slatepencil-top_3 [&:focus-visible]:slatepencil-left_3 [&:focus-visible]:slatepencil-z_50 [&:focus-visible]:slatepencil-bdr_md [&:focus-visible]:slatepencil-bg-c_background.primary [&:focus-visible]:slatepencil-px_3 [&:focus-visible]:slatepencil-py_2 [&:focus-visible]:slatepencil-ring_{borderWidths.focused}_solid_{colors.accent.accent9}"
        }
      >
        <Text render={<span />} weight="medium">
          Skip to main content
        </Text>
      </a>
      {hasDrawer ? (
        <NavigationDrawer
          data-tour="navigation"
          expanded={expanded}
          onClick={noteClick}
          onExpandedChange={setExpanded}
          width={width}
          onWidthChange={setWidth}
          rail={
            <ShellRail
              activeArea={areaId}
              onOpenArea={openArea}
              onPrefetchArea={prefetchArea}
              user={user}
              onSearch={() => setSearchOpen(true)}
            />
          }
          footer={<ShellFooter settingsActive={areaId === ADMIN_AREA.id} />}
          header={
            <NavigationDrawerHeader
              icon={<Avatar src={logoUrl ?? undefined} name={workspaceName} />}
              title={workspaceName}
              menu={<AccountMenu workspaceName={workspaceName} logoUrl={logoUrl} />}
              menuWidth={ACCOUNT_MENU_WIDTH}
              actions={<NavigationDrawerCollapseButton onClick={() => setExpanded(false)} />}
            />
          }
        >
          <NavigationDrawerModeTransition mode={areaId} order={AREA_ORDER}>
            {areaId === AI_AREA.id ? (
              <AiNav />
            ) : (
              <AreaNav area={NAV_AREAS.find((area) => area.id === areaId) ?? HOME_AREA} />
            )}
          </NavigationDrawerModeTransition>
        </NavigationDrawer>
      ) : null}
      {isHomePage ? (
        <MobileHome workspaceName={workspaceName} logoUrl={logoUrl}>
          {children}
        </MobileHome>
      ) : (
        <PageBody>
          <TopBar
            title={page.title}
            icon={page.icon}
            onSearch={() => setSearchOpen(true)}
            start={
              expanded || !hasDrawer ? undefined : (
                <NavigationDrawerCollapseButton action="expand" onClick={() => setExpanded(true)} />
              )
            }
          />
          <div
            id="main-content"
            tabIndex={-1}
            // The skip link moves focus here; the page is not a control, so it needs no ring.
            className={
              "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov-y_auto"
            }
            style={{ paddingBlockEnd: isMobile ? MOBILE_NAVIGATION_BAR_CLEARANCE : undefined }}
          >
            {children ?? (
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center"
                }
              >
                <IconLayoutDashboard size={32} color="var(--t-font-color-light)" />
              </div>
            )}
          </div>
        </PageBody>
      )}
      <div ref={registerPanelSlot} className={"slatepencil-d_contents"} />
      {isMobile ? (
        <MobileNavigationBar
          resetKey={pathname}
          activeItem={isHomePage ? "home" : undefined}
          items={[
            { name: "home", label: "Home", icon: IconHome, onClick: () => router.push("/home") },
            {
              name: "search",
              label: "Search",
              icon: IconSearch,
              onClick: () => setSearchOpen(true),
            },
            {
              name: "chat",
              label: "New chat",
              icon: IconComment,
              onClick: () => router.push("/ai"),
            },
          ]}
        />
      ) : null}
      <GlobalSearch open={searchOpen} onOpenChange={setSearchOpen} userId={user.id} />
    </div>
  );
}
