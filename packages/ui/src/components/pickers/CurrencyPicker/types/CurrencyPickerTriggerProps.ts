import { type DropdownTriggerProps } from "../../../navigation/Dropdown/types/structure/DropdownTriggerProps";

export type CurrencyPickerTriggerProps = Omit<
  DropdownTriggerProps,
  "children" | "value" | "openOnHover" | "delay" | "closeDelay" | "handle" | "payload"
> & {
  value: string;
};
