"use client";

import { useAnimate } from "motion/react-mini";
import { useLayoutEffect } from "react";
import { SPACING_TOKENS } from "../../../../design-tokens/foundations/geometry/spacing";
import { useMotionTransition } from "../../../utilities/motion/useMotionTransition";
import type { EntranceProps } from "./types/EntranceProps";

const enterTransform = `translateY(${SPACING_TOKENS["1"].light})`;

export function Entrance({ trigger, className, children }: EntranceProps) {
  const [scope, animate] = useAnimate<HTMLDivElement>();
  const { duration, ease } = useMotionTransition();

  useLayoutEffect(() => {
    if (!scope.current) return;
    const animation = animate(
      scope.current,
      {
        opacity: duration === 0 ? 1 : [0, 1],
        transform: duration === 0 ? "none" : [enterTransform, "none"],
      },
      { duration, ease },
    );
    return () => animation.stop();
  }, [animate, duration, ease, scope, trigger]);

  return (
    <div ref={scope} className={className}>
      {children}
    </div>
  );
}
