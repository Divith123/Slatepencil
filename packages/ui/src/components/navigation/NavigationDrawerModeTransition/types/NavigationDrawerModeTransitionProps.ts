import { type ComponentProps } from "react";

export type NavigationDrawerModeTransitionProps = ComponentProps<"div"> & {
  /** Active mode. Changing it plays the transition. */
  mode: string;
  /**
   * Modes in the order of the mode switcher; it decides which side the new content enters from.
   * Define it once at module level: a new array every render restarts the animation.
   */
  order: readonly string[];
};
