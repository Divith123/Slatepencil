import { type ComponentProps } from "react";

export type ChatMessageProps = ComponentProps<"div"> & {
  /** `user` is a bubble aligned to the end; `assistant` is plain text across the full width. */
  author: "user" | "assistant";
  /** Shows the waiting mark of an assistant reply that has not started writing yet. */
  pending?: boolean;
};
