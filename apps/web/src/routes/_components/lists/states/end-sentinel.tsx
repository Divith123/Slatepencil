import { useEffect, useRef } from "react";

/** The nearest ancestor that scrolls, or `null` when the page itself does. */
function scrollParent(element: HTMLElement): HTMLElement | null {
  for (let parent = element.parentElement; parent; parent = parent.parentElement) {
    const { overflowY } = getComputedStyle(parent);
    if (overflowY === "auto" || overflowY === "scroll") return parent;
  }
  return null;
}

/**
 * Sits at the end of a long list and calls `onReach` when it scrolls into view, so the next page
 * can be fetched before the person gets there. Renders nothing while there is no more to load.
 * `version` changes whenever rows are added, so the check runs again if the end is still on screen.
 */
export function EndSentinel({
  active,
  version,
  onReach,
}: {
  active: boolean;
  version: number;
  onReach: () => void;
}) {
  const sentinel = useRef<HTMLDivElement>(null);
  const reached = useRef(onReach);
  useEffect(() => {
    reached.current = onReach;
  }, [onReach]);

  useEffect(() => {
    const element = sentinel.current;
    if (!element || !active) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) reached.current();
      },
      // Watched from inside the scrolling list, so the margin counts: the next page is asked for
      // while the person is still a few screens from the end.
      { root: scrollParent(element), rootMargin: "400px" },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [active, version]);

  return active ? <div ref={sentinel} aria-hidden className={"slatepencil-h_1px"} /> : null;
}
