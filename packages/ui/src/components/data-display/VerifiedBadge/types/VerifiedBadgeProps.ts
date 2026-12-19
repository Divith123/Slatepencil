export type VerifiedBadgeVariant = "default" | "light" | "dark" | "gold";

export type VerifiedBadgeSize = "sm" | "md" | "lg" | "xl";

export type VerifiedBadgeProps = {
  /** The colourway: `default` blue on light surfaces, `light` on blue or dark ones, `dark` on light ones, `gold` for the top tier. */
  variant?: VerifiedBadgeVariant;
  /** Width and height, from the icon scale: 14, 16, 20 and 24px. */
  size?: VerifiedBadgeSize;
  /** The name read to assistive technology. */
  label?: string;
  className?: string;
};
