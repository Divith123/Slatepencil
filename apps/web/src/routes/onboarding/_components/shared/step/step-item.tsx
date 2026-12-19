import { useEffect, useRef, type ReactNode } from "react";

import { useStepDirection } from "./step-direction";

const SLIDE_OFFSET_PX = 12;
const STAGGER_MS = 70;
const DURATION_MS = 300;

/**
 * One block of a step. Blocks fade in and slide into place one after another, starting from
 * below when the wizard moves forward and from above when it moves back. Skipped for people who
 * ask for reduced motion.
 */
export function StepItem({
  index,
  className,
  children,
}: {
  index: number;
  className?: string;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const direction = useStepDirection();

  useEffect(() => {
    const element = ref.current;
    if (!element || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const offset = direction === "backward" ? -SLIDE_OFFSET_PX : SLIDE_OFFSET_PX;
    const animation = element.animate(
      [
        { opacity: 0, transform: `translate3d(0, ${offset}px, 0)` },
        { opacity: 1, transform: "none" },
      ],
      {
        duration: DURATION_MS,
        delay: index * STAGGER_MS,
        easing: "ease-in-out",
        fill: "backwards",
      },
    );
    return () => animation.cancel();
  }, [direction, index]);

  return (
    <div ref={ref} className={className}>
      {children}
    </div>
  );
}
