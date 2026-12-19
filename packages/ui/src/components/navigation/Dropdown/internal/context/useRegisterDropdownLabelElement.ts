import { isNonEmptyString } from "../../../../../utilities/guards/guards";
import { useCallback } from "react";

import { isDefined } from "../../../../../utilities/guards/isDefined";

export const useRegisterDropdownLabelElement = (registerElementId: (id: string) => () => void) =>
  useCallback(
    (element: HTMLElement | null) => {
      if (!isDefined(element) || !isNonEmptyString(element.id)) {
        return;
      }

      return registerElementId(element.id);
    },
    [registerElementId],
  );
