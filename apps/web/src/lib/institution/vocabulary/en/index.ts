import type { Rule } from "../types.js";
import { BASE } from "./base.js";
import { COMMON_RULES } from "./common.js";
import { HIGHER_RULES } from "./higher.js";
import { SCHOOL_RULES } from "./school.js";
import { STAGE_RULES } from "./stage-rules.js";
import { TRAINING_RULES } from "./training.js";

/** English: the base words and every rule that changes them. */
export const ENGLISH = {
  base: BASE,
  rules: [
    ...STAGE_RULES,
    ...SCHOOL_RULES,
    ...HIGHER_RULES,
    ...TRAINING_RULES,
    ...COMMON_RULES,
  ] as readonly Rule[],
};
