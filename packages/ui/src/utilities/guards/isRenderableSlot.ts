import { isBoolean } from "./guards";
import { type ReactNode } from "react";

import { isDefined } from "./isDefined";

export const isRenderableSlot = (slot: ReactNode) =>
  isDefined(slot) && !isBoolean(slot) && slot !== "";
