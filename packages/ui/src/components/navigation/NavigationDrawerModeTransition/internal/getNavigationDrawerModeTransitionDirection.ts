/**
 * `1` when the new content enters from the end side (moving to a later mode),
 * `-1` when it enters from the start side. Mirrors under right-to-left text.
 */
export const getNavigationDrawerModeTransitionDirection = ({
  order,
  previousMode,
  nextMode,
  textDirection,
}: {
  order: readonly string[];
  previousMode: string;
  nextMode: string;
  textDirection: "ltr" | "rtl";
}): 1 | -1 => {
  const isMovingForward = order.indexOf(nextMode) > order.indexOf(previousMode);
  const isEnteringFromTheRight = textDirection === "rtl" ? !isMovingForward : isMovingForward;

  return isEnteringFromTheRight ? 1 : -1;
};
