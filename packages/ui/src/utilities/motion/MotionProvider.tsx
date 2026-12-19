"use client";

import { domAnimation, LazyMotion, MotionConfig } from "motion/react";
import type { ReactNode } from "react";

import { useMotionTransition } from "./useMotionTransition";

export function MotionProvider({ children }: { children: ReactNode }) {
  const transition = useMotionTransition();

  return (
    <MotionConfig reducedMotion="user" transition={{ type: "tween", ...transition }}>
      <LazyMotion features={domAnimation} strict>
        {children}
      </LazyMotion>
    </MotionConfig>
  );
}
