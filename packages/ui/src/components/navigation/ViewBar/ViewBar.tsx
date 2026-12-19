"use client";

import { clsx } from "clsx";

import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";

import { viewBarRecipe } from "./ViewBar.classes";
import { type ViewBarProps } from "./types/ViewBarProps";

const styles = viewBarRecipe();

export const ViewBar = ({ start, end, details, className, ref, ...props }: ViewBarProps) => (
  <div
    data-tour="view"
    role="toolbar"
    {...props}
    ref={ref}
    className={clsx(styles.root, className)}
  >
    <div className={styles.bar}>
      <div className={styles.start}>{start}</div>
      <div className={styles.end}>{end}</div>
    </div>
    {isRenderableSlot(details) ? <div className={styles.details}>{details}</div> : null}
  </div>
);
