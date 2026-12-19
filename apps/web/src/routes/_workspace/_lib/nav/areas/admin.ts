import {
  IconBuilding,
  IconCalendarTime,
  IconCellphone,
  IconFileCheck,
  IconKey,
  IconLock,
  IconPlugin,
  IconSafetyCertificate,
  IconSettings,
  IconStorage,
  IconSun,
  IconUser,
  IconWorkflow,
  IconWorld,
} from "@repo/ui";

import type { Terms } from "@/lib/institution/terms";

import { SCHOOLING } from "../sets";
import type { NavArea } from "../types";

/** What the academic years page is called: a training centre or an unclassified one runs sessions (spec 5.4). */
export const yearsLabel = (t: Terms): string => t.modules.academicYears;

/**
 * Settings (master spec 5): the person's own account, then the institution, who may do what, the
 * rules it answers to, its data, and what it connects to. It is reached from the foot of the panel,
 * not from the rail. Only what exists shows; the rest is on the Roadmap.
 * FUTURE(spec 4.1): a panel keeps to five section headers; this one has seven. They show only
 * where something in them is built, so a person sees three or four today. Revisit when more are.
 * FUTURE(spec 12.3): "Admin" is the internal area id; routes under /settings keep working.
 */
export const ADMIN_AREA: NavArea = {
  id: "admin",
  label: "Settings",
  icon: IconSettings,
  sections: [
    {
      title: "My account",
      entries: [
        { id: "settings.profile", label: "Profile", icon: IconUser, href: "/settings/profile" },
        {
          id: "settings.experience",
          label: "Experience",
          icon: IconSun,
          href: "/settings/experience",
        },
        { id: "settings.security", label: "Security", icon: IconLock, href: "/settings/security" },
      ],
    },
    {
      title: "Organization",
      entries: [
        {
          id: "settings.institution",
          label: "Institution",
          icon: IconBuilding,
          href: "/settings/institution",
          modules: [1],
          owner: true,
        },
        {
          id: "settings.years",
          label: yearsLabel,
          icon: IconCalendarTime,
          href: "/settings/academic-years",
          permission: "settings.workspace",
        },
        {
          // The wording, numbering and signatory of certificates (spec M30: "Settings → document rules").
          id: "settings.certificates",
          label: "Certificate templates",
          icon: IconFileCheck,
          href: "/settings/certificates",
          permission: "settings.workspace",
        },
        {
          id: "settings.sites",
          label: (t) => t.modules.campuses,
          icon: IconWorld,
          modules: [48],
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "multisite",
        },
      ],
    },
    {
      title: "Access",
      entries: [
        {
          id: "settings.members",
          label: "Members & roles",
          icon: IconKey,
          href: "/settings/members",
          modules: [49],
          alsoMatches: ["/settings/roles"],
        },
      ],
    },
    {
      title: "Governance",
      entries: [
        {
          // Evidence and accreditation, apart from who may do what (spec 12.3). Restricted.
          id: "settings.compliance",
          label: "Compliance",
          icon: IconSafetyCertificate,
          modules: [41],
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "compliance_pack",
        },
      ],
    },
    {
      title: "Data",
      entries: [
        {
          // Imports, exports, retention and recovery: restricted, never a casual screen (spec J10).
          id: "settings.data",
          label: "Data & records",
          icon: IconStorage,
          href: "/settings/data",
          permission: "settings.workspace",
          modules: [50],
        },
      ],
    },
    {
      title: "Automation",
      entries: [
        {
          id: "settings.workflows",
          label: "Workflows",
          icon: IconWorkflow,
          href: "/settings/workflows",
          permission: "settings.workspace",
          modules: [44],
        },
        {
          id: "settings.integrations",
          label: "Integrations",
          icon: IconPlugin,
          href: "/settings/integrations",
          permission: "settings.security",
          modules: [47],
        },
      ],
    },
    {
      title: "Experiences",
      entries: [
        {
          // Set-up for the learner, guardian and teacher experiences and the phone apps. People use
          // those from their own sign-in, not from this panel (spec 5.6).
          id: "settings.portals",
          label: "Portals & apps",
          icon: IconCellphone,
          modules: [17, 18, 19, 51],
        },
      ],
    },
  ],
};
