import type { IconComponent } from "@repo/ui";

import { areaLabel, NAV_AREAS } from "../areas";
import { visibleSections, type NavWho } from "../visibility/visible-sections";

export interface SearchDestination {
  /** The navigation entry's id: stable, never translated. */
  id: string;
  label: string;
  href: string;
  /** Other paths that count as being on this page. */
  alsoMatches?: readonly string[];
  /** The area it belongs to, in the institution's own word for it. */
  where: string;
  icon: IconComponent;
  keywords: readonly string[];
}

export interface PlanningDestination {
  id: string;
  label: string;
  where: string;
  icon: IconComponent;
  /** An institution of this type can switch it on, and has not. */
  optional: boolean;
}

/**
 * Words that find a page without being its label (spec 11.2 common tasks). They are looked up by
 * the entry's id, so a page the person cannot open has no words in the search either.
 */
const SEARCH_WORDS: Readonly<Record<string, readonly string[]>> = {
  "home.dashboard": ["home", "overview", "summary"],
  "home.tasks": ["to do", "todo", "queue", "approvals", "pending"],
  "home.calendar": ["holidays", "events", "dates", "schedule"],
  "people.admission-leads": ["enquiries", "leads", "prospects", "follow up", "crm"],
  "people.admissions": ["applications", "applicants", "offers", "enrol", "intake"],
  "people.groups": [
    "classes",
    "sections",
    "grades",
    "programmes",
    "years",
    "batches",
    "class teacher",
  ],
  "people.students": [
    "students",
    "pupils",
    "learners",
    "guardians",
    "parents",
    "import",
    "spreadsheet",
  ],
  "people.staff": [
    "teachers",
    "faculty",
    "lecturers",
    "employees",
    "invite",
    "designation",
    "department",
    "hr",
  ],
  "people.payroll": ["salary", "payslip", "pay", "leave", "holiday request", "time off"],
  "people.requests": ["service desk", "tickets", "help desk", "approval"],
  "people.certificates": ["bonafide", "transfer certificate", "documents", "issue"],
  "learn.timetable": ["periods", "schedule", "lessons", "subjects", "week", "bell", "sessions"],
  "learn.attendance": ["register", "absent", "present", "late", "roll call", "mark"],
  "learn.curriculum": ["syllabus", "lesson plan", "teaching plan", "subjects"],
  "learn.assignments": ["homework", "assignments", "submissions", "due"],
  "learn.exams": ["tests", "papers", "marks", "invigilation", "results"],
  "learn.reports": ["report card", "marksheet", "grades", "transcript"],
  "learn.question-bank": [
    "questions",
    "quiz",
    "mcq",
    "blueprint",
    "question paper",
    "multiple choice",
  ],
  "finance.fees": [
    "dues",
    "payments",
    "receipts",
    "collect",
    "invoice",
    "tuition",
    "fee structure",
  ],
  "finance.aid": ["bursary", "grant", "waiver", "concession", "financial aid", "scholarship"],
  "finance.accounting": ["ledger", "bank", "journal", "books", "reconcile"],
  "campus.library": ["books", "catalogue", "loans", "issue", "return", "fines"],
  "campus.transport": ["routes", "buses", "vehicles", "driver", "stops", "seats"],
  "campus.gate": [
    "visitors",
    "pass",
    "security",
    "guard",
    "pickup",
    "collect",
    "handover",
    "badge",
    "entry",
  ],
  "campus.meals": [
    "canteen",
    "meals",
    "lunch",
    "menu",
    "wallet",
    "balance",
    "top up",
    "allergy",
    "allergies",
    "diet",
    "refund",
    "meal plan",
    "subscription",
  ],
  "campus.id-cards": [
    "card",
    "id card",
    "badge",
    "qr",
    "scan",
    "scanner",
    "access",
    "door",
    "lost card",
    "replace",
    "revoke",
  ],
  "campus.residence": [
    "hostel",
    "residence",
    "boarding",
    "dormitory",
    "dorm",
    "beds",
    "rooms",
    "roll call",
    "warden",
  ],
  "engage.messages": ["inbox", "chat", "conversation", "family", "reply", "contact", "urgent"],
  "settings.integrations": ["api", "key", "webhook", "oneroster", "roster", "sync", "connect"],
  "settings.workflows": ["approval", "approvals", "flow", "escalation", "sign-off", "authorise"],
  "engage.forms": [
    "survey",
    "poll",
    "feedback",
    "consent",
    "permission",
    "questionnaire",
    "responses",
  ],
  "engage.notices": ["announcements", "circulars", "messages", "communication", "news"],
  "settings.profile": ["account", "name", "photo", "me"],
  "settings.experience": ["theme", "dark mode", "appearance", "language"],
  "settings.security": ["password", "two-factor", "2fa", "passkey", "account", "sign in"],
  "settings.institution": ["school", "organisation", "details", "logo", "address"],
  "settings.years": ["academic year", "terms", "session", "rollover"],
  "settings.certificates": ["templates", "certificate design"],
  "settings.members": ["team", "invite", "roles", "people", "permissions", "access"],
  "settings.data": ["export", "import", "backup", "records"],
};

/**
 * The pages this person may open, as the search lists them (spec 11.2). They come from the same
 * evaluator as the sidebar, so a page the sidebar hides is never offered here and an institution
 * sees its own words. Pages that do not open yet are not in this list.
 * This is the menu, not the lock: the page and the API check access again when a result is chosen.
 */
export function searchDestinations(who: NavWho): SearchDestination[] {
  return NAV_AREAS.flatMap((area) => {
    const where = areaLabel(area, who.terms.type);
    return visibleSections(area, who, "daily").flatMap((section) =>
      section.entries.flatMap((entry) =>
        entry.href === undefined
          ? []
          : [
              {
                id: entry.id,
                label: entry.label,
                href: entry.href,
                alsoMatches: entry.alsoMatches,
                where,
                icon: entry.icon,
                keywords: SEARCH_WORDS[entry.id] ?? [],
              },
            ],
      ),
    );
  });
}

/**
 * The modules still to come, for the people who plan (spec 12.2 "Planning" category). Nobody else
 * is told what is planned. None of these opens; choosing one shows the Roadmap.
 */
export function planningDestinations(who: NavWho): PlanningDestination[] {
  if (!who.planned) return [];
  return NAV_AREAS.flatMap((area) => {
    const where = areaLabel(area, who.terms.type);
    return visibleSections(area, who, "roadmap").flatMap((section) =>
      section.entries.map((entry) => ({
        id: entry.id,
        label: entry.label,
        where,
        icon: entry.icon,
        optional: entry.optional,
      })),
    );
  });
}
