"use client";

import { useEffect, useEffectEvent, useState } from "react";
import type { DriveStep } from "driver.js";
import { startTour } from "./startTour";

export function useTour(steps: () => DriveStep[], resetKey: string) {
  const [requested, setRequested] = useState<string | null>(null);
  const [error, setError] = useState<Error | null>(null);
  const getSteps = useEffectEvent(steps);
  useEffect(() => {
    if (requested !== resetKey) {
      if (requested !== null) setRequested(null);
      return;
    }
    let active = true;
    let destroy: (() => void) | undefined;
    const frame = requestAnimationFrame(() => {
      void Promise.resolve()
        .then(() => {
          const targets = getSteps();
          return startTour(targets, () => {
            if (active) {
              setRequested(null);
            }
          });
        })
        .then((tour) => {
          if (!active) {
            tour.destroy();
            return;
          }
          const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
          const updateMotion = () =>
            tour.setConfig({ ...tour.getConfig(), animate: !motion.matches });
          updateMotion();
          motion.addEventListener("change", updateMotion);
          destroy = () => {
            motion.removeEventListener("change", updateMotion);
            tour.destroy();
          };
          tour.drive();
        })
        .catch((failure: unknown) => {
          if (!active) return;
          setRequested(null);
          setError(failure instanceof Error ? failure : new Error("The tour could not be opened."));
        });
    });
    return () => {
      active = false;
      cancelAnimationFrame(frame);
      destroy?.();
    };
  }, [requested, resetKey]);
  function start() {
    setError(null);
    setRequested(resetKey);
  }
  return { start, active: requested === resetKey, error };
}
