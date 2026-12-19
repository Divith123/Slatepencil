import { type Select as SelectPrimitive } from "@base-ui/react/select";

import { type InputSize } from "../../../inputs/types/InputSize";

export type SelectTriggerProps = SelectPrimitive.Trigger.Props & {
  /** Visual size of the trigger. */
  size?: InputSize;
};
