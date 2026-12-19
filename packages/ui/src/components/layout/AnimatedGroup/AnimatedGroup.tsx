"use client";

import { AnimatePresence, useIsPresent, useReducedMotion } from "motion/react";
import * as m from "motion/react-m";
import type { AnimatedGroupProps } from "./types/AnimatedGroupProps";

import { clsx } from "clsx";
import { animatedGroupRecipe } from "./AnimatedGroup.classes";

const styles = animatedGroupRecipe();

function AnimatedGroupRoot({ children, className }: AnimatedGroupProps) {
  return (
    <div className={clsx(styles.root, className)}>
      <AnimatePresence initial={false}>{children}</AnimatePresence>
    </div>
  );
}

function AnimatedGroupItem({ children, className }: AnimatedGroupProps) {
  const present = useIsPresent();
  const reduced = useReducedMotion();

  return (
    <m.div
      inert={!present}
      aria-hidden={!present || undefined}
      className={clsx(styles.item, className)}
      initial={reduced ? false : { height: 0, opacity: 0 }}
      animate={{ height: "auto", opacity: 1 }}
      exit={{ height: 0, opacity: 0 }}
    >
      {children}
    </m.div>
  );
}

export const AnimatedGroup = { Root: AnimatedGroupRoot, Item: AnimatedGroupItem };
