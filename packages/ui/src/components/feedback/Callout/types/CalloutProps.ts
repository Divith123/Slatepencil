import { type IconComponent } from "../../../../icons/types/IconComponent";
import { type CalloutVariant } from "./CalloutVariant";

export type CalloutProps = {
  variant: CalloutVariant;
  title: string;
  description?: string;
  width?: "auto" | "full";
  Icon?: IconComponent;
  action?: {
    label: string;
    onClick: () => void;
  };
  closeLabel?: string;
  /** Shows a close button; the callout hides itself and then calls this. */
  onClose?: () => void;
};
