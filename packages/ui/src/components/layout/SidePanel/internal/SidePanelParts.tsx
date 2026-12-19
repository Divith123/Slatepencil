"use client";

import { clsx } from "clsx";

import {
  type SidePanelBodyProps,
  type SidePanelFooterProps,
  type SidePanelTopBarProps,
} from "../types/SidePanelProps";

import { sidePanelRecipe } from "../SidePanel.classes";

const styles = sidePanelRecipe();

export const SidePanelTopBar = ({ start, end, className, ref, ...props }: SidePanelTopBarProps) => (
  <div {...props} ref={ref} className={clsx(styles.topBar, className)}>
    <div className={styles.topBarStart}>{start}</div>
    <div className={styles.topBarEnd}>{end}</div>
  </div>
);

export const SidePanelBody = ({ className, ref, ...props }: SidePanelBodyProps) => (
  <div {...props} ref={ref} className={clsx(styles.body, className)} />
);

export const SidePanelFooter = ({ className, ref, ...props }: SidePanelFooterProps) => (
  <div {...props} ref={ref} className={clsx(styles.footer, className)} />
);
