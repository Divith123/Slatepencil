import { type DropdownTriggerProps } from "../../../navigation/Dropdown/types/structure/DropdownTriggerProps";

import { type PhoneCountryOption } from "./PhoneCountryOption";

export type PhoneCountryPickerTriggerProps = Omit<
  DropdownTriggerProps,
  "children" | "render" | "nativeButton" | "aria-label"
> & {
  country?: PhoneCountryOption;
  "aria-label": string;
};
