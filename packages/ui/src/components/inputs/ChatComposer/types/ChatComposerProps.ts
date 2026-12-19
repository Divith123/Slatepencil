import { type ComponentProps, type ReactNode } from "react";

export type ChatComposerProps = Omit<
  ComponentProps<"textarea">,
  "value" | "onChange" | "onSubmit" | "children"
> & {
  value: string;
  onValueChange: (value: string) => void;
  /** Called by the send button and by Enter. Shift and Enter add a line. */
  onSubmit: () => void;
  /** Called by the stop button that replaces send while a reply is being written. */
  onStop?: () => void;
  /** A reply is being written: the send button becomes stop. */
  streaming?: boolean;
  /** Controls before the send button, such as an attachment menu. */
  actions?: ReactNode;
  /** Disables only the send button, leaving the text editable, for example when no provider is set up. */
  sendDisabled?: boolean;
  /** Puts the cursor in the box when it appears. */
  /** `mount` puts the cursor in the editor as soon as it appears. */
  focus?: "mount" | "none";
  sendLabel?: string;
  stopLabel?: string;
};
