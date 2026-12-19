import type { ReactNode } from "react";

import { PageContent, TabList, type IconComponent } from "@repo/ui";

import { useTabParam } from "@/routes/_components/layout/module/use-tab-param";

export interface PageTab {
  id: string;
  label: string;
  icon: IconComponent;
}

/**
 * A settings page split into tabs: the tab bar stays put while the content under it scrolls.
 * The chosen tab is kept in the address, as `useTabParam` does.
 */
export function TabbedPage({
  label,
  tabs,
  initialTab,
  lead,
  children,
}: {
  label: string;
  tabs: readonly PageTab[];
  initialTab?: string;
  /** Shown above the content of every tab. */
  lead?: ReactNode;
  children: (tab: string) => ReactNode;
}) {
  const [tab, select] = useTabParam(
    tabs.map((candidate) => candidate.id),
    initialTab,
  );

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov_hidden"
      }
    >
      <TabList aria-label={label} align="center" value={tab} onValueChange={select} tabs={tabs} />
      <div className={"slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto"}>
        <PageContent>
          {lead}
          {children(tab)}
        </PageContent>
      </div>
    </div>
  );
}
