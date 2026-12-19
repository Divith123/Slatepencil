import { useMemo, type ReactNode } from "react";

import { IconAlignLeft, TabList, useMediaQuery, type IconComponent } from "@repo/ui";

import { useTabParam } from "./use-tab-param";

/**
 * Below this the details no longer sit beside the sheets: with the menu and a 380px column taken,
 * a table would have room for little more than its first column.
 */
const COMPACT = "(max-width: 1200px)";

export interface AsideTab {
  id: string;
  label: string;
  icon: IconComponent;
  content: ReactNode;
}

/**
 * A record's page: its details in a column on the left, and on the right a row of tabs for what
 * hangs off it. Where the screen is narrow the details become a tab of their own. The chosen tab is
 * kept in the address, so a reload or a shared link opens the same one.
 */
export function AsideTabsPage({
  label,
  aside,
  tabs,
  initialTab,
}: {
  /** Names the page's parts for assistive technology: "Exam". */
  label: string;
  aside: ReactNode;
  tabs: readonly AsideTab[];
  initialTab?: string;
}) {
  const compact = useMediaQuery(COMPACT);
  const all = useMemo<AsideTab[]>(
    () => [
      ...(compact
        ? [
            {
              id: "details",
              label: "Details",
              icon: IconAlignLeft,
              content: <div className={"slatepencil-ov-y_auto"}>{aside}</div>,
            },
          ]
        : []),
      ...tabs,
    ],
    [aside, compact, tabs],
  );
  const [chosen, select] = useTabParam([...tabs.map((tab) => tab.id), "details"], initialTab);
  const current = all.find((tab) => tab.id === chosen) ?? tabs[0];

  return (
    <div className={"slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1"}>
      {compact ? null : (
        <aside
          aria-label={`${label} details`}
          className={
            "slatepencil-d_flex slatepencil-w_380px slatepencil-flex-sh_0 slatepencil-flex-d_column slatepencil-ov-y_auto slatepencil-border-right-style_solid slatepencil-bd-r-w_default slatepencil-bd-c_border.color.light"
          }
        >
          {aside}
        </aside>
      )}
      <section
        aria-label={`${label} sheets`}
        className={
          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
        }
      >
        <TabList
          aria-label={`${label} pages`}
          value={current?.id ?? ""}
          onValueChange={select}
          tabs={all}
        />
        <div
          className={
            "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
          }
        >
          {current?.content}
        </div>
      </section>
    </div>
  );
}
