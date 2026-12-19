import { use } from "react";

import { isDefined } from "../../../../../utilities/guards/isDefined";

import { DropdownContext } from "./DropdownContext";

export const useDropdownContext = () => {
  const context = use(DropdownContext);

  if (!isDefined(context)) {
    throw new Error("Dropdown components must be inside Dropdown.Root");
  }

  return context;
};
