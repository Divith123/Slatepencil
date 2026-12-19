import { type MascotProps as PageMascotProps } from "page-mascot";

import { type CAST } from "../internal/cast";

/** A character of the cast, picked by what the screen is empty of. */
export type MascotName = keyof typeof CAST;

export type MascotProps = Pick<PageMascotProps, "className" | "label"> & {
  /** Which character: the one whose meaning matches what is missing here. */
  name: MascotName;
  /** Width and height in px. 140 to 176 suits an empty state, 96 to 120 a card. */
  size?: number;
};
