import { type NavigationDrawerSubItemState } from "../types/NavigationDrawerSubItemState";

import { navigationDrawerItemRecipe } from "../NavigationDrawerItem.classes";

const styles = navigationDrawerItemRecipe();

export const NavigationDrawerItemBreadcrumb = ({
  state,
}: {
  state: NavigationDrawerSubItemState;
}) => {
  const hasBar = state !== "last-not-selected" && state !== "last-selected";
  const isBarDark = state === "intermediate-before-selected";
  const isElbowDark = state === "intermediate-selected" || state === "last-selected";
  const isGapDark =
    state === "intermediate-before-selected" ||
    state === "intermediate-selected" ||
    state === "last-selected";

  return (
    <span className={styles.breadcrumb} aria-hidden>
      <span className={styles.breadcrumbGap} data-dark={isGapDark || undefined} />
      <span className={styles.breadcrumbElbow} data-dark={isElbowDark || undefined} />
      {hasBar && <span className={styles.breadcrumbBar} data-dark={isBarDark || undefined} />}
    </span>
  );
};
