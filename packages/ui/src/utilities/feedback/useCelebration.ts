"use client";

import { useEffect, type RefObject } from "react";

export function useCelebration(
  source: RefObject<HTMLElement | null>,
  effect: "confetti" | "sparkles" | null,
) {
  useEffect(() => {
    const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
    if (!effect || motion.matches) return;
    let active = true;
    let clear: (() => void) | undefined;
    const stop = () => {
      active = false;
      clear?.();
    };
    const onMotionChange = () => {
      if (motion.matches) stop();
    };
    motion.addEventListener("change", onMotionChange);
    void import("party-js")
      .then(({ confetti, sparkles }) => {
        if (!active || motion.matches || !source.current?.isConnected) return;
        const celebration =
          effect === "confetti"
            ? confetti(source.current, { count: 32 })
            : sparkles(source.current, { count: 8 });
        clear = () => celebration.stop();
      })
      .catch((failure: unknown) => console.error("Celebration could not be loaded", failure));
    return () => {
      stop();
      motion.removeEventListener("change", onMotionChange);
    };
  }, [effect, source]);
}
