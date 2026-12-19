import {
  IconBill,
  IconBriefcase,
  IconBrain,
  IconCertificate,
  IconContacts,
  IconFlag,
  IconHeartHand,
  IconMortarboard,
  IconPresentation,
  IconShield,
  IconTicket,
  IconUserPlus,
  IconUsersGroup,
} from "@repo/ui";

import { SCHOOLING, TAUGHT } from "../sets";
import type { NavArea } from "../types";

/**
 * Admissions, academic records, staff and student support (master spec 5). Student support holds the
 * daily services (requests, certificates) and the restricted ones (conduct, wellbeing, safeguarding,
 * learning support). A restricted row is only a door: who may open it, and what they may read inside,
 * is decided by grants on the records, never by this list.
 * Requests is live: each type routes to the people who own it, and a complaint is kept to the
 * administrators. FUTURE(spec 7.3): the restricted grants (`student.health.read`,
 * `safeguarding.case.read` and the like) do not exist yet, so the restricted rows wait for them.
 */
export const PEOPLE_AREA: NavArea = {
  id: "people",
  label: "People",
  icon: IconUsersGroup,
  sections: [
    {
      title: "Admissions",
      entries: [
        {
          id: "people.admission-leads",
          label: (t) => t.leads,
          icon: IconContacts,
          href: "/admission-leads",
          modules: [4],
          permission: "admissions.view",
        },
        {
          id: "people.admissions",
          label: (t) => t.admissions,
          icon: IconUserPlus,
          href: "/admissions",
          modules: [3],
          permission: "admissions.view",
        },
      ],
    },
    {
      title: "Academic records",
      entries: [
        {
          id: "people.groups",
          label: (t) => t.group.many,
          icon: IconPresentation,
          href: "/classes",
          modules: [1],
        },
        {
          id: "people.students",
          label: (t) => t.person.many,
          icon: IconMortarboard,
          href: "/students",
          modules: [2],
          sensitive: "personal",
        },
      ],
    },
    {
      title: "Staff",
      entries: [
        {
          id: "people.staff",
          label: "Staff",
          icon: IconBriefcase,
          href: "/staff",
          modules: [15],
          permission: "staff.view",
          sensitive: "personal",
        },
        {
          id: "people.payroll",
          label: "Payroll & leave",
          icon: IconBill,
          href: "/payroll",
          modules: [16],
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "payroll",
          sensitive: "financial",
        },
      ],
    },
    {
      title: "Student support",
      entries: [
        {
          id: "people.requests",
          label: "Requests",
          icon: IconTicket,
          href: "/requests",
          modules: [31],
          permission: "requests.view",
        },
        {
          id: "people.certificates",
          label: "Certificates",
          icon: IconCertificate,
          href: "/certificates",
          modules: [30],
          permission: "certificates.view",
        },
        {
          id: "people.conduct",
          label: (t) => t.modules.conduct,
          icon: IconFlag,
          modules: [32],
          // A university has no conduct row at all (spec 5.3); a training centre may switch one on.
          types: ["school", "college"],
          optionalFor: ["training", "other"],
          capability: "conduct",
          sensitive: "personal",
        },
        {
          id: "people.wellbeing",
          label: "Wellbeing",
          icon: IconHeartHand,
          modules: [33],
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "counselling",
          sensitive: "health",
        },
        {
          // New scoped workstream (spec 8.1): its own trained lead and its own grants.
          id: "people.safeguarding",
          label: "Safeguarding",
          icon: IconShield,
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "safeguarding",
          sensitive: "safeguarding",
        },
        {
          // New scoped workstream (spec 8.1). A university calls it accessibility support.
          id: "people.learning-support",
          label: (t) => t.modules.learningSupport,
          icon: IconBrain,
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "learning_support",
          sensitive: "health",
        },
      ],
    },
  ],
};
