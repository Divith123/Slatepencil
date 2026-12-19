import { IconBank, IconBankCard, IconCash, IconGift, IconReceipt } from "@repo/ui";

import { SCHOOLING, TAUGHT } from "../sets";
import type { NavArea } from "../types";

/** Student billing and aid, then the institution's own accounts (master spec 5). */
export const FINANCE_AREA: NavArea = {
  id: "finance",
  label: "Finance",
  icon: IconBank,
  sections: [
    {
      title: "Student finance",
      entries: [
        {
          id: "finance.fees",
          label: "Fees",
          icon: IconBankCard,
          href: "/fees",
          modules: [5],
          permission: "fees.view",
          sensitive: "financial",
        },
        {
          id: "finance.aid",
          label: (t) => t.modules.financialAid,
          icon: IconGift,
          href: "/scholarships",
          modules: [40],
          permission: "scholarships.view",
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "financial_aid",
          sensitive: "financial",
        },
      ],
    },
    {
      title: "Accounts",
      entries: [
        {
          id: "finance.accounting",
          label: "Accounting",
          icon: IconCash,
          href: "/accounting",
          modules: [6],
          permission: "accounting.view",
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "accounting",
          sensitive: "financial",
        },
        {
          // FUTURE(spec 2, 8 M26): procurement may belong in Campus operations; decide by persona tests.
          id: "finance.procurement",
          label: "Procurement",
          icon: IconReceipt,
          modules: [26],
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "procurement",
          sensitive: "financial",
        },
      ],
    },
  ],
};
