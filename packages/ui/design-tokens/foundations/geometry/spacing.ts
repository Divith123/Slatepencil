import { token } from "../../token";
import { spacing } from "../metrics";

export const SPACING_TOKENS = Object.fromEntries(
  Object.entries(spacing).map(([key, value]) => [key, token(`${value / 16}rem`)]),
) as Record<keyof typeof spacing, ReturnType<typeof token>>;
