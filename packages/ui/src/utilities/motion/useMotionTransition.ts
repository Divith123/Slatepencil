"use client";

import { useReducedMotion } from "motion/react";
import {
  ANIMATION_TOKENS,
  PRACTICAL_ENTER_EASING,
} from "../../../design-tokens/foundations/effects/animation";

const duration = Number.parseFloat(ANIMATION_TOKENS.duration.medium.light) / 1000;

export function useMotionTransition() {
  const reduced = useReducedMotion();
  return { duration: reduced ? 0 : duration, ease: PRACTICAL_ENTER_EASING };
}
