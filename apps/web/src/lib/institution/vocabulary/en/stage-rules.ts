import type { Rule } from "../types.js";
import { BRITAIN, GULF } from "./countries.js";
import { STAGES } from "./stages.js";

const at = (id: string, country: readonly string[], stages: keyof typeof STAGES): Rule => ({
  id: `stages.${id}`,
  when: { country },
  set: { schoolStages: STAGES[stages] },
});

/**
 * How each country lays its schooling out. These hold for any institution that has school years,
 * a junior college included; which of them one institution runs follows its kind and the levels it
 * said it teaches (`resolve.ts`).
 */
export const STAGE_RULES: readonly Rule[] = [
  at("pakistan", ["PK"], "pakistan"),
  at("bangladesh", ["BD"], "bangladesh"),
  at("nepal", ["NP"], "nepal"),
  at("sri-lanka", ["LK"], "sriLanka"),
  at("united-states", ["US"], "unitedStates"),
  at("canada", ["CA"], "canada"),
  at("britain", BRITAIN, "britain"),
  at("ireland", ["IE"], "ireland"),
  at("australia", ["AU"], "australia"),
  at("new-zealand", ["NZ"], "newZealand"),
  at("south-africa", ["ZA"], "southAfrica"),
  at("kenya", ["KE"], "kenya"),
  at("uganda", ["UG"], "uganda"),
  at("tanzania", ["TZ"], "tanzania"),
  at("nigeria", ["NG", "SL", "GM"], "nigeria"),
  at("ghana", ["GH"], "ghana"),
  at("singapore", ["SG"], "singapore"),
  at("malaysia", ["MY"], "malaysia"),
  at("hong-kong", ["HK", "MO"], "hongKong"),
  at("philippines", ["PH"], "philippines"),
  at("emirates", ["AE"], "emirates"),
  at(
    "gulf",
    GULF.filter((code) => code !== "AE"),
    "gulf",
  ),
  at("jordan", ["JO"], "gulf"),
  at("egypt", ["EG"], "egypt"),
  at("caribbean", ["JM", "TT", "BB", "BS", "GY", "BZ"], "caribbean"),
];
