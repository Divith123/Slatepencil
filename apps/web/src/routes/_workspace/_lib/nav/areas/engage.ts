import {
  IconAnnouncement,
  IconCelebrate,
  IconChatSmileAi,
  IconCheckbox,
  IconMedal,
  IconMessage,
} from "@repo/ui";

import { SCHOOLING } from "../sets";
import type { NavArea } from "../types";

/**
 * Notices and messages, then community (master spec 5). Portals are not here: they are other
 * people's own experiences, set up under Settings › Experiences (spec 5.6, 12.3).
 * FUTURE(spec 8.1): a restricted child-welfare case is never shown in Engage (spec 1, ownership map).
 */
export const ENGAGE_AREA: NavArea = {
  id: "engage",
  label: "Engage",
  icon: IconChatSmileAi,
  sections: [
    {
      title: "Communication",
      entries: [
        {
          id: "engage.notices",
          label: (t) => t.notice.many,
          icon: IconAnnouncement,
          href: "/notices",
          modules: [20],
          permission: "communication.view",
        },
        {
          // Messages, inbox and delivery are one workspace beside published notices (audit 2).
          id: "engage.messages",
          label: "Messages",
          icon: IconMessage,
          href: "/messages",
          permission: "messages.view",
        },
        {
          id: "engage.forms",
          label: "Forms & surveys",
          icon: IconCheckbox,
          href: "/forms",
          modules: [45],
          permission: "forms.view",
        },
      ],
    },
    {
      title: "Community",
      entries: [
        {
          id: "engage.events",
          label: (t) => t.modules.events,
          icon: IconCelebrate,
          modules: [37],
        },
        {
          id: "engage.alumni",
          label: "Alumni",
          icon: IconMedal,
          modules: [36],
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "alumni",
        },
      ],
    },
  ],
};
