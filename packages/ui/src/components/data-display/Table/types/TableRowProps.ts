import { type useRender } from "@base-ui/react/use-render";

export type TableRowProps = useRender.ComponentProps<"div"> & {
  /**
   * Width of each column, as the CSS `grid-auto-columns` value, for example `"150px 1fr 40px"`.
   * Give the header row and every body row the same value so the columns line up.
   */
  columns?: string;
  /** Replaces `columns` on phones. */
  mobileColumns?: string;
  /** Highlights the row as chosen. */
  selected?: boolean;
  /** Tints the row while its details are open. */
  expanded?: boolean;
  /**
   * Gives the row hover feedback and a pointer. Set automatically when the row has an `onClick`
   * or is rendered as a link.
   */
  clickable?: boolean;
};
