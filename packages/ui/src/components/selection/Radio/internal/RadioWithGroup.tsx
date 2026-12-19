"use client";

import { RadioGroup } from "../../RadioGroup/RadioGroup";
import { Radio as BaseRadio } from "../Radio";

/** Group parts sit on their item so compound usage reads naturally. */
export const Radio = Object.assign(BaseRadio, { Group: RadioGroup });
