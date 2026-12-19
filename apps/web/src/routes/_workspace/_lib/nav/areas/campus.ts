import {
  IconBed,
  IconBook,
  IconBox,
  IconBus,
  IconDoor,
  IconForkKnife,
  IconIdCard,
  IconMap,
  IconTool,
  IconTrophy,
} from "@repo/ui";

import { DISTANCE_KINDS, SCHOOLING, TAUGHT } from "../sets";
import type { NavArea } from "../types";

/**
 * Services people use on a site, then the operations behind them (master spec 5). A training centre
 * calls the area Operations, since it may have no campus to speak of.
 * FUTURE(spec 1, 14 decision 2): "Operations" for training is a proposal that needs a findability
 * test; "Campus" is the safe default. An institution of no set type keeps Campus (spec 5.5).
 */
export const CAMPUS_AREA: NavArea = {
  id: "campus",
  label: "Campus",
  labelByType: { training: "Operations" },
  icon: IconMap,
  sections: [
    {
      title: "Services",
      entries: [
        {
          id: "campus.library",
          label: "Library",
          icon: IconBook,
          href: "/library",
          modules: [21],
          permission: "library.view",
          // FUTURE(spec 5.5, 12.5 check G): Library is optional for an institution of no set type,
          // which should start minimal. It stays on for them while it is a built, used page, since
          // there is no way yet to declare the capability and hiding it would lose a working link.
          types: [...SCHOOLING, "other"],
          optionalFor: ["training"],
          capability: "library",
        },
        {
          id: "campus.transport",
          label: "Transport",
          icon: IconBus,
          href: "/transport",
          modules: [24],
          permission: "transport.view",
          // FUTURE(spec 5.5, 12.5 check G): as for the library.
          types: [...SCHOOLING, "other"],
          optionalFor: ["training"],
          capability: "transport",
          exceptKinds: DISTANCE_KINDS,
        },
        {
          id: "campus.residence",
          label: (t) => t.modules.residence,
          icon: IconBed,
          href: "/hostel",
          modules: [22],
          permission: "hostel.view",
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "boarding",
          exceptKinds: DISTANCE_KINDS,
          sensitive: "personal",
        },
        {
          id: "campus.meals",
          label: (t) => t.modules.meals,
          icon: IconForkKnife,
          href: "/canteen",
          modules: [23],
          permission: "canteen.view",
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "meals",
          sensitive: "health",
        },
        {
          id: "campus.sports",
          label: "Sports",
          icon: IconTrophy,
          modules: [38],
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "sports",
        },
      ],
    },
    {
      title: "Operations",
      entries: [
        {
          id: "campus.inventory",
          label: "Inventory",
          icon: IconBox,
          modules: [25],
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "inventory",
        },
        {
          id: "campus.facilities",
          label: "Facilities",
          icon: IconTool,
          modules: [27],
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "facilities",
        },
        {
          id: "campus.gate",
          label: "Gate & visitors",
          icon: IconDoor,
          href: "/gate",
          modules: [28],
          permission: "gate.view",
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "gate",
          sensitive: "safeguarding",
        },
        {
          id: "campus.id-cards",
          label: "ID cards",
          icon: IconIdCard,
          href: "/cards",
          modules: [29],
          permission: "scans.view",
          types: SCHOOLING,
          optionalFor: ["training", "other"],
          capability: "gate",
          sensitive: "personal",
        },
      ],
    },
  ],
};
