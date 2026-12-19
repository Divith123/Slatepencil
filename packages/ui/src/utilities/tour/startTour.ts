"use client";

import type { DriveStep } from "driver.js";
import { tourRecipe } from "./tour.classes";

function plainText(value: string | undefined) {
  if (value === undefined) return undefined;
  const node = document.createElement("span");
  node.textContent = value;
  return node.innerHTML;
}

export async function startTour(steps: DriveStep[], onDestroyed: (completed: boolean) => void) {
  const { driver } = await import("driver.js");
  const safeSteps: DriveStep[] = [];
  for (const step of steps) {
    const element =
      typeof step.element === "string"
        ? document.querySelector(step.element)
        : typeof step.element === "function"
          ? step.element()
          : step.element;
    if (
      step.element &&
      (!element ||
        element.getClientRects().length === 0 ||
        element.closest('[inert], [aria-hidden="true"]'))
    )
      continue;
    safeSteps.push({
      ...step,
      element: element ?? undefined,
      popover: step.popover
        ? {
            ...step.popover,
            title: plainText(step.popover.title),
            description: plainText(step.popover.description),
          }
        : undefined,
    });
  }
  if (safeSteps.length === 0) throw new Error("There is nothing to tour on this page yet.");
  let ended = false;
  const finish = (completed: boolean) => {
    if (ended) return;
    ended = true;
    onDestroyed(completed);
  };
  return driver({
    steps: safeSteps,
    animate: !window.matchMedia("(prefers-reduced-motion: reduce)").matches,
    showProgress: true,
    disableActiveInteraction: true,
    popoverClass: tourRecipe(),
    nextBtnText: "Next",
    prevBtnText: "Back",
    doneBtnText: "Done",
    closeBtnLabel: "Close tour",
    onDestroyStarted: (_element, _step, { driver: activeTour, reason }) => {
      activeTour.destroy();
      finish(reason === "done");
    },
    onDestroyed: (_element, _step, { reason }) => finish(reason === "done"),
  });
}
