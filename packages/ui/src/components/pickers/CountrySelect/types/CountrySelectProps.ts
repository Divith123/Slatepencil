import { type DropdownContentProps } from "../../../navigation/Dropdown/types/structure/DropdownContentProps";
import { type DropdownTriggerProps } from "../../../navigation/Dropdown/types/structure/DropdownTriggerProps";

import { type CountryChoice } from "./CountryChoice";

export type CountrySelectProps = Omit<
  DropdownTriggerProps,
  "children" | "value" | "defaultValue" | "onChange" | "openOnHover" | "delay" | "closeDelay"
> & {
  countries: readonly CountryChoice[];
  value: string;
  onValueChange: (value: string) => void;
  label?: string;
  searchLabel?: string;
  noCountryLabel?: string;
  noResultsLabel?: string;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  popupProps?: Omit<
    DropdownContentProps,
    "children" | "aria-label" | "aria-labelledby" | "keepMounted"
  >;
};
