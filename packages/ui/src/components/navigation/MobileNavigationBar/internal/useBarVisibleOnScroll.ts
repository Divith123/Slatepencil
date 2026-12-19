"use client";

import { useEffect, useState } from "react";

import {
  getNextNavigationBarScrollState,
  INITIAL_NAVIGATION_BAR_SCROLL_STATE,
  type NavigationBarScrollState,
} from "./getNextNavigationBarScrollState";

/**
 * Whether a bar should be visible given how the page scrolls. The capture phase sees every
 * container's scrolls. `resetKey` restarts the accumulated direction, so the first small
 * scroll after navigating does not cross the threshold on its own.
 */
export const useBarVisibleOnScroll = (resetKey: string | undefined) => {
  const [visibility, setVisibility] = useState({ resetKey, isVisible: true });

  if (visibility.resetKey !== resetKey) {
    setVisibility({ resetKey, isVisible: true });
  }

  useEffect(() => {
    const lastScrollTopByElement = new WeakMap<Element, number>();
    let scrollState: NavigationBarScrollState = INITIAL_NAVIGATION_BAR_SCROLL_STATE;

    const handleScroll = (event: Event) => {
      const scrolledElement = event.target;
      if (!(scrolledElement instanceof Element)) {
        return;
      }
      const scrollTopInPx = scrolledElement.scrollTop;
      scrollState = getNextNavigationBarScrollState({
        scrollTopInPx,
        lastScrollTopInPx: lastScrollTopByElement.get(scrolledElement),
        currentState: scrollState,
      });
      lastScrollTopByElement.set(scrolledElement, scrollTopInPx);
      const { isVisible } = scrollState;
      // Scroll events fire every frame; keep the same state object (no render) until it flips.
      setVisibility((current) =>
        current.resetKey === resetKey && current.isVisible === isVisible
          ? current
          : { resetKey, isVisible },
      );
    };

    document.addEventListener("scroll", handleScroll, { capture: true, passive: true });
    return () => document.removeEventListener("scroll", handleScroll, { capture: true });
  }, [resetKey]);

  return visibility.isVisible;
};
