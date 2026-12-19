const SCROLL_DELTA_TO_TOGGLE_IN_PX = 24;
const SCROLL_TOP_ALWAYS_VISIBLE_IN_PX = 8;

export type NavigationBarScrollState = {
  accumulatedDeltaInPx: number;
  isVisible: boolean;
};

export const INITIAL_NAVIGATION_BAR_SCROLL_STATE: NavigationBarScrollState = {
  accumulatedDeltaInPx: 0,
  isVisible: true,
};

/** Hides the bar after scrolling down 24px, shows it after scrolling up 24px, and always near the top. */
export const getNextNavigationBarScrollState = ({
  scrollTopInPx,
  lastScrollTopInPx,
  currentState,
}: {
  scrollTopInPx: number;
  lastScrollTopInPx: number | undefined;
  currentState: NavigationBarScrollState;
}): NavigationBarScrollState => {
  // A container restoring its scroll position would otherwise read as a jump down from 0.
  if (lastScrollTopInPx === undefined) {
    return currentState;
  }

  const deltaInPx = scrollTopInPx - lastScrollTopInPx;

  // Horizontal scrolls fire the same event and must not touch the accumulated direction.
  if (deltaInPx === 0) {
    return currentState;
  }

  if (scrollTopInPx <= SCROLL_TOP_ALWAYS_VISIBLE_IN_PX) {
    return INITIAL_NAVIGATION_BAR_SCROLL_STATE;
  }

  const hasDirectionChanged = Math.sign(currentState.accumulatedDeltaInPx) !== Math.sign(deltaInPx);
  const accumulatedDeltaInPx = hasDirectionChanged
    ? deltaInPx
    : currentState.accumulatedDeltaInPx + deltaInPx;

  if (accumulatedDeltaInPx > SCROLL_DELTA_TO_TOGGLE_IN_PX) {
    return { accumulatedDeltaInPx, isVisible: false };
  }
  if (accumulatedDeltaInPx < -SCROLL_DELTA_TO_TOGGLE_IN_PX) {
    return { accumulatedDeltaInPx, isVisible: true };
  }
  return { accumulatedDeltaInPx, isVisible: currentState.isVisible };
};
