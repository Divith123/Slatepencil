import type { ReactNode } from "react";

import { PageHeader, SearchTrigger, type IconComponent } from "@repo/ui";

import { PageTourButton } from "../../_components/layout/page-tour-button";

import { registerActionsSlot } from "@/lib/shell/page-actions";

/**
 * Title bar of the workspace pages: the title, the search in the middle, and the page's own buttons,
 * which arrive through `PageActions` in the slot at the end of the bar.
 */
export function TopBar({
  title,
  icon,
  start,
  onSearch,
}: {
  title: ReactNode;
  /** Left out when the title is a breadcrumb. */
  icon?: IconComponent;
  start?: ReactNode;
  /** Opens the search, the same dialog as Ctrl or Cmd plus K. */
  onSearch: () => void;
}) {
  return (
    <PageHeader
      title={title}
      icon={icon}
      start={start}
      center={
        <SearchTrigger
          data-tour="search"
          placeholder="Lost something?"
          shortcut={["Mod", "K"]}
          onClick={onSearch}
        />
      }
    >
      <PageTourButton />
      <div data-tour="actions" ref={registerActionsSlot} className={"slatepencil-d_contents"} />
    </PageHeader>
  );
}
