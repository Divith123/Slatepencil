import { isDefined } from "../../../../../utilities/guards/isDefined";

import { type DropdownDismissEvent } from "../../types/structure/DropdownDismissEvent";
import { getDropdownDismissTarget } from "./getDropdownDismissTarget";

export const isDropdownDismissPrevented = ({
  onDismiss,
  event,
}: {
  onDismiss: ((dismissEvent: DropdownDismissEvent) => void) | undefined;
  event: Event;
}) => {
  if (!isDefined(onDismiss)) {
    return false;
  }

  let isPrevented = false;

  onDismiss({
    target: getDropdownDismissTarget(event),
    type: event.type,
    preventDefault: () => {
      isPrevented = true;
    },
  });

  return isPrevented;
};
