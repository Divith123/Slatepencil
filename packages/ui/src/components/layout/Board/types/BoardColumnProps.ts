import { type ReactNode } from "react";

import { type useRender } from "@base-ui/react/use-render";

export type BoardColumnProps = Omit<useRender.ComponentProps<"section">, "title"> & {
  /** The column's name, with whatever sits beside it, such as a tag and a count. */
  header: ReactNode;
  /** Controls at the end of the header, such as a button that adds a card to this column. */
  actions?: ReactNode;
  /** Below the cards, outside the scrolling area: a button that loads more. */
  footer?: ReactNode;
  /** A card is being held over this column and may be dropped here. */
  dropTarget?: boolean;
  /** A card is being held over this column and may not be dropped here. */
  dropRefused?: boolean;
};
