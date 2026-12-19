import { type ReactNode } from "react";

export type EditableTextProps = {
  value: string;
  /** What the text is, used for the accessible names: "Class name". */
  label: string;
  /** `editing` starts in edit mode with the text selected. */
  initialMode?: "reading" | "editing";
  disabled?: boolean;
  /** `allow` lets the text be cleared; `restore` puts the old text back when it is emptied. */
  whenEmpty?: "restore" | "allow";
  /** Saves the new text. Reject to put the old text back; `onError` then hears why. */
  onSave: (next: string) => Promise<void>;
  onError?: (failure: unknown) => void;
  /** Called once editing is over, whether the text was saved or not. */
  onFinish?: () => void;
  /** How the text reads when it is not being edited. */
  children: ReactNode;
};
