"use client";

import { clsx } from "clsx";

import { notificationCounterRecipe } from "./NotificationCounter.classes";

const styles = notificationCounterRecipe();

type NotificationCounterProps = {
  count: number;
  variant?: "primary" | "secondary";
  className?: string;
};

export const NotificationCounter = ({
  count,
  variant = "primary",
  className,
}: NotificationCounterProps) => {
  return (
    <div className={clsx(styles.notificationCounter, styles[variant], className)}>{count}</div>
  );
};
