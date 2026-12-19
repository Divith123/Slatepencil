"use client";

import { clsx } from "clsx";
import { useLayoutEffect, useRef, useState } from "react";

import { NAVIGATION_DRAWER_MODE_TRANSITION } from "./internal/NavigationDrawerModeTransitionTiming";
import { navigationDrawerModeTransitionRecipe } from "./NavigationDrawerModeTransition.classes";
import { type NavigationDrawerModeTransitionProps } from "./types/NavigationDrawerModeTransitionProps";
import { getNavigationDrawerModeTransitionDirection } from "./internal/getNavigationDrawerModeTransitionDirection";

const styles = navigationDrawerModeTransitionRecipe();

export const NavigationDrawerModeTransition = ({
  mode,
  order,
  className,
  children,
  ...props
}: NavigationDrawerModeTransitionProps) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [previousMode, setPreviousMode] = useState(mode);
  const [direction, setDirection] = useState<1 | -1 | null>(null);

  if (mode !== previousMode) {
    setPreviousMode(mode);
    setDirection(
      getNavigationDrawerModeTransitionDirection({
        order,
        previousMode,
        nextMode: mode,
        textDirection: document.documentElement.dir === "rtl" ? "rtl" : "ltr",
      }),
    );
  }

  useLayoutEffect(() => {
    const container = containerRef.current;
    if (direction === null || container === null) {
      return;
    }
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }

    const { durationInMs, easing, offsetInPx } = NAVIGATION_DRAWER_MODE_TRANSITION;
    const animation = container.animate(
      [
        { opacity: 0, transform: `translateX(${direction * offsetInPx}px)` },
        { opacity: 1, transform: "translateX(0)" },
      ],
      { duration: durationInMs, easing },
    );

    return () => animation.cancel();
  }, [direction, mode]);

  return (
    <div {...props} ref={containerRef} className={clsx(styles.root, className)}>
      {children}
    </div>
  );
};
