import { Link } from "@/lib/nav";
import type { ReactNode } from "react";

import { PageTourButton } from "../../_components/layout/page-tour-button";

import { useNavigationState } from "@/lib/navigation/state";
import {
  IconSettings,
  Link as TextLink,
  NavigationDrawer,
  NavigationDrawerCollapseButton,
  NavigationDrawerHeader,
  NavigationDrawerItem,
  NavigationDrawerSection,
  PageBody,
  PageHeader,
  useNavigationDrawer,
} from "@repo/ui";

function NeedHelp() {
  const { expanded } = useNavigationDrawer();

  return expanded ? (
    <TextLink href="#not-sure" underline="none">
      Need help?
    </TextLink>
  ) : null;
}

/**
 * The shell for the first screen after onboarding. The school structure does
 * not exist yet, so Setup is the only thing in the product that is real to
 * point at, and this page offers no other destination to wander off to.
 */
export function SetupShell({ children }: { children: ReactNode }) {
  const { expanded, setExpanded, width, setWidth } = useNavigationState();

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-h_100dvh slatepencil-w_100% slatepencil-ov_hidden slatepencil-bg-c_grayScale.gray3"
      }
    >
      <NavigationDrawer
        data-tour="navigation"
        expanded={expanded}
        onExpandedChange={setExpanded}
        width={width}
        onWidthChange={setWidth}
        header={
          <NavigationDrawerHeader
            title="Slatepencil"
            actions={<NavigationDrawerCollapseButton onClick={() => setExpanded(false)} />}
          />
        }
        footer={<NeedHelp />}
      >
        <nav aria-label="Main">
          <NavigationDrawerSection>
            <NavigationDrawerItem
              render={<Link href="/setup" />}
              icon={IconSettings}
              label="Setup"
              active
            />
          </NavigationDrawerSection>
        </nav>
      </NavigationDrawer>
      <PageBody>
        <PageHeader
          title="Setup"
          icon={IconSettings}
          start={
            expanded ? undefined : (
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
        >
          {children}
        </div>
      </PageBody>
    </div>
  );
}
