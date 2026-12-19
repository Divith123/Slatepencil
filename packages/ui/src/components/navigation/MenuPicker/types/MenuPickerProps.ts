import { type IconComponent } from "../../../../icons";

export type MenuPickerProps = {
  id: string;
  className?: string;
  disabled?: boolean;
  icon: IconComponent;
  label?: string;
  onClick?: () => void;
  selected?: boolean;
  /** `hidden` keeps the label for assistive technology but does not draw it. */
  labelDisplay?: "shown" | "hidden";
  testId?: string;
  tooltipContent?: string;
  tooltipDelay?: number;
  tooltipOffset?: number;
};
