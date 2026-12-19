"use client";

import { AnimatePresence } from "motion/react";
import type { ReactNode } from "react";

export function OverlayPresence({ children }: { children: ReactNode }) {
  return <AnimatePresence initial={false}>{children}</AnimatePresence>;
}
