/** Height of the floating bar: a 40px button, 4px padding on both sides and the 2px border. */
const MOBILE_NAVIGATION_BAR_HEIGHT = "50px";

/**
 * Bottom space a scrolling page needs so its last content is not hidden under the bar.
 * Use it as `padding-block-end` while the bar is shown.
 */
export const MOBILE_NAVIGATION_BAR_CLEARANCE = `calc(${MOBILE_NAVIGATION_BAR_HEIGHT} + 2 * var(--t-spacing-3) + env(safe-area-inset-bottom, 0px))`;
