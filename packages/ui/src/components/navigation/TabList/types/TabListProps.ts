import { type ComponentProps, type ReactElement, type ReactNode } from "react";

import { type IconComponent } from "../../../../icons";

export type TabListItem = {
  id: string;
  label: ReactNode;
  icon?: IconComponent;
  /** Content after the label, such as a count. */
  badge?: ReactNode;
  disabled?: boolean;
  /**
   * Renders the tab as another element, such as `<Link href="…" />`, so it navigates. Tabs
   * without it are buttons that report through `onValueChange`.
   */
  render?: ReactElement;
};

export type TabListProps = Omit<ComponentProps<"nav">, "children" | "onChange"> & {
  /** Names the group of tabs for assistive technology. */
  "aria-label": string;
  tabs: readonly TabListItem[];
  /** `id` of the current tab. */
  value: string;
  onValueChange?: (id: string) => void;
  /** `center` centres the tabs in the bar, as settings pages do. */
  align?: "start" | "center";
};
