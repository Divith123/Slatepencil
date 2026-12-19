import { typography, type TypeRole } from "@repo/ui/metrics";

import { fontFamilyFor } from "./font-family";

const weightValues = { regular: 400, medium: 500, semibold: 600, bold: 700 } as const;

export type FontWeight = keyof typeof weightValues;

export function face(weight: FontWeight, text?: string) {
  return { fontFamily: fontFamilyFor(weightValues[weight], text) };
}

export function metrics(role: TypeRole) {
  const { size, leading } = typography[role];
  return { fontSize: size, lineHeight: size * leading };
}

export const scale = {
  sm: metrics("caption"),
  md: metrics("body"),
  xl: metrics("h5"),
  xxl: metrics("h4"),
  xxxl: metrics("h3"),
  xxxxl: metrics("h2"),
} as const;
