import { type useRender } from "@base-ui/react/use-render";

export type BoardCardProps = useRender.ComponentProps<"div"> & {
  /** The card is being carried: the place it left shows faded. */
  dragging?: boolean;
  /** This is the copy that follows the pointer while a card is carried. */
  floating?: boolean;
  /** The card can be opened, so it shows a pointer and a focus ring. */
  interactive?: boolean;
};
