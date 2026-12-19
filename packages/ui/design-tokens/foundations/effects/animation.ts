import { token } from "../../token";

const PRACTICAL_EXIT_EASING = [0.6, 0, 0.8, 0.6] as const;
export const PRACTICAL_ENTER_EASING = [0.4, 1, 0.6, 1] as const;

export const ANIMATION_TOKENS = {
  duration: {
    instant: token("0ms"),
    xxshort: token("50ms"),
    xshort: token("100ms"),
    short: token("150ms"),
    medium: token("200ms"),
    long: token("250ms"),
    xlong: token("400ms"),
    xxlong: token("600ms"),
    loop: token("2s"),
    /** Spinner cycle for the Loader's nine-dot wave: 1.2s. */
    spinner: token("1.2s"),
    /** Pulse cycle for loading dots and avatar rings: 800ms. */
    pulse: token("800ms"),
    /** Shimmer cycle for skeleton placeholders: 1.5s. */
    shimmer: token("1.5s"),
  },
  easing: {
    /** Constant speed, for the Loader's spinner wave. */
    linear: token("linear"),
    inPractical: token(`cubic-bezier(${PRACTICAL_EXIT_EASING.join(", ")})`),
    inoutBold: token("cubic-bezier(0.4, 0, 0, 1)"),
    outPractical: token(`cubic-bezier(${PRACTICAL_ENTER_EASING.join(", ")})`),
    outBold: token("cubic-bezier(0, 0.4, 0, 1)"),
  },
};
