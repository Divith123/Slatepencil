"use client";

import { clsx } from "clsx";
import { useId } from "react";

import { verifiedBadgeRecipe } from "./VerifiedBadge.classes";
import { CHECK_PATH, FILLS, GOLD_GRADIENT, SEAL_PATH, VIEW_BOX } from "./internal/artwork";
import { type VerifiedBadgeProps } from "./types/VerifiedBadgeProps";

const styles = verifiedBadgeRecipe();

export const VerifiedBadge = ({
  variant = "default",
  size = "md",
  label = "Verified",
  className,
}: VerifiedBadgeProps) => {
  const gradientId = useId();
  const fills = FILLS[variant];
  const sealFill = fills.seal ?? `url(#${gradientId})`;

  return (
    <svg
      role="img"
      aria-label={label}
      viewBox={VIEW_BOX}
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={clsx(styles.root, className)}
      data-size={size}
      data-variant={variant}
    >
      {fills.seal === null ? (
        <defs>
          <linearGradient
            id={gradientId}
            x1={GOLD_GRADIENT.x1}
            y1={GOLD_GRADIENT.y1}
            x2={GOLD_GRADIENT.x2}
            y2={GOLD_GRADIENT.y2}
            gradientUnits="userSpaceOnUse"
          >
            {GOLD_GRADIENT.stops.map((stop) => (
              <stop key={stop.offset} offset={stop.offset} stopColor={stop.color} />
            ))}
          </linearGradient>
        </defs>
      ) : null}
      <path fillRule="evenodd" clipRule="evenodd" d={SEAL_PATH} fill={sealFill} />
      <path d={CHECK_PATH} fill={fills.check} />
    </svg>
  );
};
