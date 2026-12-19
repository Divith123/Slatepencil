"use client";

import { clsx } from "clsx";

import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";

import { appRailRecipe } from "./AppRail.classes";
import { type AppRailProps } from "./types/AppRailProps";

const styles = appRailRecipe();

export const AppRail = ({ footer, className, children, ...props }: AppRailProps) => (
  <nav {...props} className={clsx(styles.root, className)}>
    <div className={styles.group}>{children}</div>
    {isRenderableSlot(footer) && <div className={styles.group}>{footer}</div>}
  </nav>
);
