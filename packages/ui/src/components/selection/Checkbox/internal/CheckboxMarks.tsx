import { type SVGProps } from "react";

const markProps = {
  "aria-hidden": true,
  fill: "none",
  strokeLinecap: "round",
  strokeLinejoin: "round",
  strokeWidth: 2,
  viewBox: "0 0 24 24",
} satisfies SVGProps<SVGSVGElement>;

/** The tick drawn inside a checked box. The stroke colour comes from the stylesheet. */
export const CheckboxCheckMark = ({ className }: { className?: string }) => (
  <svg {...markProps} className={className}>
    <path d="M5 12l5 5l10 -10" />
  </svg>
);

/** The dash drawn inside an indeterminate box. */
export const CheckboxMinusMark = ({ className }: { className?: string }) => (
  <svg {...markProps} className={className}>
    <path d="M5 12l14 0" />
  </svg>
);
