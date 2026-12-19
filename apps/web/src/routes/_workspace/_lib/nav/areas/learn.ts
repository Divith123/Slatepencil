import {
  IconAward,
  IconCalendarAdd,
  IconCalendarDay,
  IconClipboard,
  IconCompass,
  IconFile,
  IconFolder,
  IconLayers,
  IconMicroscope,
  IconPencilRuler,
  IconPenNib,
  IconQuestion,
  IconSchedule,
  IconTable,
  IconTarget,
  IconTask,
  IconVideo,
} from "@repo/ui";

import { HIGHER, TAUGHT, WITH_CAREERS } from "../sets";
import type { NavArea } from "../types";

/**
 * Teaching, assessment, academic progress, careers and research (master spec 5). Student attendance
 * lives here; staff attendance and leave are People › Payroll & leave (spec 12.3).
 * FUTURE(spec 9 J02, J03, J06): attendance offline sync, moderation and publication, and the
 * registrar's rules (prerequisites, holds, waitlists) need server work before these rows can open.
 */
export const LEARN_AREA: NavArea = {
  id: "academics",
  label: "Learn",
  icon: IconPenNib,
  sections: [
    {
      title: "Teaching",
      entries: [
        {
          id: "learn.timetable",
          // A training centre runs sessions, not a weekly timetable (spec 5.4).
          label: (t) => t.modules.timetable,
          icon: IconSchedule,
          href: "/timetable",
          modules: [8],
          permission: "timetable.view",
        },
        {
          id: "learn.attendance",
          label: "Attendance",
          icon: IconTask,
          href: "/attendance",
          modules: [7],
          permission: "attendance.view",
        },
        {
          id: "learn.curriculum",
          label: (t) => t.modules.curriculum,
          icon: IconLayers,
          modules: [14],
          href: "/curriculum",
          permission: "curriculum.view",
        },
        {
          id: "learn.assignments",
          label: (t) => t.modules.homework,
          icon: IconClipboard,
          modules: [11],
          href: "/homework",
          permission: "homework.view",
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "homework",
        },
        {
          id: "learn.online",
          label: "Online learning",
          icon: IconVideo,
          modules: [12],
          types: TAUGHT,
          optionalFor: ["other"],
          capability: "online_learning",
        },
      ],
    },
    {
      title: "Assessment",
      entries: [
        {
          id: "learn.exams",
          label: (t) => t.exam.many,
          icon: IconPencilRuler,
          href: "/exams",
          modules: [9],
          permission: "exams.view",
        },
        {
          id: "learn.reports",
          label: (t) => t.reportCard.many,
          icon: IconFile,
          href: "/report-cards",
          modules: [10],
          permission: "exams.view",
        },
        {
          id: "learn.question-bank",
          label: "Question bank",
          icon: IconQuestion,
          href: "/questions",
          alsoMatches: ["/question-papers"],
          modules: [13],
          permission: "questions.view",
        },
      ],
    },
    {
      title: "Academic progress",
      entries: [
        {
          // The registrar's work: course offerings, prerequisites, holds, waitlists (spec 8.1, J06).
          id: "learn.registration",
          label: "Course registration",
          icon: IconCalendarAdd,
          types: HIGHER,
        },
        {
          id: "learn.advising",
          label: "Advising",
          icon: IconCompass,
          types: HIGHER,
          sensitive: "personal",
        },
        {
          id: "learn.enrolment",
          label: "Enrolment",
          icon: IconCalendarDay,
          types: ["training"],
          optionalFor: ["other"],
          capability: "rolling_cohorts",
        },
        {
          id: "learn.competencies",
          label: "Competencies",
          icon: IconAward,
          types: ["training"],
        },
        {
          id: "learn.progress",
          label: "Learning progress",
          icon: IconTable,
          types: [],
          optionalFor: ["other"],
          capability: "competency_assessment",
        },
      ],
    },
    {
      title: "Careers",
      entries: [
        {
          id: "learn.placements",
          label: "Placements",
          icon: IconTarget,
          modules: [34],
          types: WITH_CAREERS,
          optionalFor: ["other"],
          capability: "placements",
        },
        {
          id: "learn.internships",
          label: (t) => t.modules.internships,
          icon: IconFolder,
          modules: [35],
          types: WITH_CAREERS,
          optionalFor: ["other"],
          capability: "internships",
        },
      ],
    },
    {
      title: "Research",
      entries: [
        {
          id: "learn.research",
          label: "Research",
          icon: IconMicroscope,
          modules: [39],
          types: HIGHER,
        },
      ],
    },
  ],
};
