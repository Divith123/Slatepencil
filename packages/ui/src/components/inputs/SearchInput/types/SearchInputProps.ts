import { type ReactElement, type ReactNode } from "react";

import { type InputProps } from "../../Input/types/InputProps";

export type SearchInputProps = InputProps & {
  filterDropdown?: (filterButton: ReactElement) => ReactNode;
  filterButtonAriaLabel?: string;
};
