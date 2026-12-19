import { type NavigationDrawerSubItemState } from "../types/NavigationDrawerSubItemState";

/**
 * Connector state of the sub-item at `index` in a list of `count` sub-items,
 * where `selectedIndex` is the active one (-1 when none is).
 */
export const getNavigationDrawerSubItemState = ({
  index,
  count,
  selectedIndex,
}: {
  index: number;
  count: number;
  selectedIndex: number;
}): NavigationDrawerSubItemState => {
  const isLast = count === 1 || index === count - 1;
  const isSelected = index === selectedIndex;

  if (isLast) {
    return isSelected ? "last-selected" : "last-not-selected";
  }
  if (isSelected) {
    return "intermediate-selected";
  }
  return index < selectedIndex ? "intermediate-before-selected" : "intermediate-after-selected";
};
