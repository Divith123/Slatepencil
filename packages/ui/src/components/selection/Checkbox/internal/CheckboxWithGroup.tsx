"use client";

import { Checkbox as BaseCheckbox } from "../Checkbox";
import { CheckboxGroup } from "./CheckboxGroup";

/** Group parts sit on their item so compound usage reads naturally. */
export const Checkbox = Object.assign(BaseCheckbox, { Group: CheckboxGroup });
