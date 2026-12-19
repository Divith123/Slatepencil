import { type NumberField } from "@base-ui/react/number-field";

export type NumberStepperProps = Omit<
  NumberField.Input.Props,
  | "children"
  | "defaultValue"
  | "disabled"
  | "max"
  | "min"
  | "name"
  | "onChange"
  | "readOnly"
  | "required"
  | "size"
  | "step"
  | "type"
  | "value"
> &
  Pick<
    NumberField.Root.Props,
    | "allowOutOfRange"
    | "defaultValue"
    | "disabled"
    | "max"
    | "min"
    | "name"
    | "onValueChange"
    | "readOnly"
    | "required"
    | "value"
  > & {
    step?: number;
    size?: "sm" | "md";
    /** `none` hides the plus and minus buttons, for a field that is mostly typed. */
    controls?: "buttons" | "none";
    decrementLabel?: string;
    incrementLabel?: string;
  };
