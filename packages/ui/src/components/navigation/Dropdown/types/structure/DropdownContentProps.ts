import { type CSSProperties } from "react";

import { type PopoverPopupProps } from "../../../../overlays/Popover/types/PopoverPopupProps";

export type DropdownContentProps = Omit<PopoverPopupProps, "arrow"> & {
  /** A fixed width. Left out, the menu sizes to its longest label (200px floor, 320px ceiling). */
  width?: CSSProperties["width"];
};
