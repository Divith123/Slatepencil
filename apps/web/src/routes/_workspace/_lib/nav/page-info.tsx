import { Link } from "@/lib/nav";
import type { ReactNode } from "react";

import type { Terms } from "@/lib/institution/terms";

import { yearsLabel } from "./areas/admin";
import {
  Breadcrumb,
  IconAnnouncement,
  IconBankCard,
  IconBed,
  IconBill,
  IconBook,
  IconBriefcase,
  IconBus,
  IconCalendar,
  IconCash,
  IconCertificate,
  IconCheckbox,
  IconClipboard,
  IconComment,
  IconContacts,
  IconDoor,
  IconFile,
  IconGift,
  IconLayers,
  IconLayoutDashboard,
  IconListCheck,
  IconMessage,
  IconMortarboard,
  IconPencilRuler,
  IconQuestion,
  IconSchedule,
  IconSchool,
  IconTask,
  IconTicket,
  IconUserPlus,
  type IconComponent,
  IconForkKnife,
  IconIdCard,
} from "@repo/ui";

interface Crumb {
  label: string;
  href?: string;
}

/** The header's breadcrumb: earlier steps are links, the last is the page itself. */
function crumbs(trail: Crumb[]): ReactNode {
  return (
    <Breadcrumb
      links={trail.map((crumb) =>
        crumb.href
          ? {
              children: crumb.label,
              href: crumb.href,
              render: <Link href={crumb.href} />,
            }
          : { children: crumb.label },
      )}
    />
  );
}

export function getPage(
  pathname: string,
  chatTitle: string,
  recordTitle: string | undefined,
  terms: Terms,
): { title: ReactNode; icon?: IconComponent } {
  if (pathname.startsWith("/ai")) {
    return { title: chatTitle, icon: IconComment };
  }
  if (pathname.startsWith("/classes")) {
    return { title: terms.group.many, icon: IconSchool };
  }
  if (pathname.startsWith("/students/")) {
    return {
      title: crumbs([
        { label: terms.person.many, href: "/students" },
        { label: recordTitle ?? terms.person.one },
      ]),
    };
  }
  if (pathname.startsWith("/students")) {
    return { title: terms.person.many, icon: IconMortarboard };
  }
  if (pathname.startsWith("/admission-leads")) {
    return {
      title: terms.leads,
      icon: IconContacts,
    };
  }
  if (pathname.startsWith("/my-tasks")) {
    return { title: "My tasks", icon: IconListCheck };
  }
  if (pathname.startsWith("/calendar")) {
    return { title: "Calendar", icon: IconCalendar };
  }
  if (pathname.startsWith("/requests")) {
    return { title: "Requests", icon: IconTicket };
  }
  if (pathname.startsWith("/curriculum/")) {
    return {
      title: crumbs([
        { label: terms.modules.curriculum, href: "/curriculum" },
        { label: recordTitle ?? "Syllabus" },
      ]),
    };
  }
  if (pathname.startsWith("/curriculum")) {
    return { title: terms.modules.curriculum, icon: IconLayers };
  }
  if (pathname.startsWith("/certificates")) {
    return { title: "Certificates", icon: IconCertificate };
  }
  if (pathname.startsWith("/admissions/")) {
    return {
      title: crumbs([
        { label: terms.admissions, href: "/admissions" },
        { label: recordTitle ?? "Applicant" },
      ]),
    };
  }
  if (pathname.startsWith("/admissions")) {
    return { title: terms.admissions, icon: IconUserPlus };
  }
  if (pathname.startsWith("/exams/")) {
    return {
      title: crumbs([
        { label: terms.exam.many, href: "/exams" },
        { label: recordTitle ?? terms.exam.one },
      ]),
    };
  }
  if (pathname.startsWith("/exams")) {
    return { title: terms.exam.many, icon: IconPencilRuler };
  }
  if (pathname.startsWith("/homework/")) {
    return {
      title: crumbs([
        { label: terms.modules.homework, href: "/homework" },
        { label: recordTitle ?? "Assignment" },
      ]),
    };
  }
  if (pathname.startsWith("/homework")) {
    return { title: terms.modules.homework, icon: IconClipboard };
  }
  if (pathname.startsWith("/questions")) {
    const [section, id] = pathname.slice("/questions".length).split("/").filter(Boolean);
    const bank = { label: "Question bank", href: "/questions" };
    if (section === undefined) return { title: "Question bank", icon: IconQuestion };
    if (section === "blueprints" || section === "papers") {
      const list = {
        label: section === "blueprints" ? "Blueprints" : "Papers",
        href: `/questions/${section}`,
      };
      if (id === undefined) return { title: crumbs([bank, { label: list.label }]) };
      return {
        title: crumbs([
          bank,
          list,
          { label: recordTitle ?? (section === "blueprints" ? "Blueprint" : "Paper") },
        ]),
      };
    }
    return { title: crumbs([bank, { label: recordTitle ?? "Question" }]) };
  }
  if (pathname.startsWith("/messages")) {
    const id = pathname.split("/")[2];
    if (id === undefined) return { title: "Messages", icon: IconMessage };
    return {
      title: crumbs([
        { label: "Messages", href: "/messages" },
        { label: recordTitle ?? "Conversation" },
      ]),
    };
  }
  if (pathname.startsWith("/forms")) {
    const id = pathname.split("/")[2];
    if (id === undefined) return { title: "Forms & surveys", icon: IconCheckbox };
    return {
      title: crumbs([
        { label: "Forms & surveys", href: "/forms" },
        { label: recordTitle ?? "Form" },
      ]),
    };
  }
  if (pathname.startsWith("/scholarships")) {
    const [section, id] = pathname.slice("/scholarships".length).split("/").filter(Boolean);
    const aid = { label: terms.modules.financialAid, href: "/scholarships" };
    if (section === undefined) return { title: terms.modules.financialAid, icon: IconGift };
    if (section === "schemes") {
      const schemes = { label: "Schemes", href: "/scholarships/schemes" };
      if (id === undefined) return { title: crumbs([aid, { label: schemes.label }]) };
      return { title: crumbs([aid, schemes, { label: recordTitle ?? "Scholarship" }]) };
    }
    return { title: crumbs([aid, { label: recordTitle ?? "Application" }]) };
  }
  if (pathname.startsWith("/report-cards")) {
    return { title: terms.reportCard.many, icon: IconFile };
  }
  if (pathname.startsWith("/library")) {
    return { title: "Library", icon: IconBook };
  }
  if (pathname.startsWith("/transport")) {
    return { title: "Transport", icon: IconBus };
  }
  if (pathname.startsWith("/gate")) {
    return { title: "Gate & visitors", icon: IconDoor };
  }
  if (pathname.startsWith("/cards")) {
    return { title: "ID cards", icon: IconIdCard };
  }
  if (pathname.startsWith("/canteen")) {
    return { title: terms.modules.meals, icon: IconForkKnife };
  }
  if (pathname.startsWith("/hostel")) {
    return { title: terms.modules.residence, icon: IconBed };
  }
  if (pathname.startsWith("/staff/")) {
    return {
      title: crumbs([{ label: "Staff", href: "/staff" }, { label: recordTitle ?? "Staff member" }]),
    };
  }
  if (pathname.startsWith("/staff")) {
    return { title: "Staff", icon: IconBriefcase };
  }
  if (pathname.startsWith("/fees")) {
    return { title: "Fees", icon: IconBankCard };
  }
  if (pathname === "/payroll" || pathname.startsWith("/payroll/")) {
    return { title: "Payroll & leave", icon: IconBill };
  }
  if (pathname.startsWith("/accounting")) {
    return { title: "Accounting", icon: IconCash };
  }
  if (pathname.startsWith("/attendance")) {
    return { title: "Attendance", icon: IconTask };
  }
  if (pathname.startsWith("/timetable")) {
    return { title: terms.modules.timetable, icon: IconSchedule };
  }
  if (pathname.startsWith("/notices")) {
    return { title: terms.notice.many, icon: IconAnnouncement };
  }
  if (pathname.startsWith("/settings/members/")) {
    return {
      title: crumbs([
        { label: "Workspace" },
        { label: "Members", href: "/settings/members" },
        { label: recordTitle ?? "Member" },
      ]),
    };
  }
  if (pathname.startsWith("/settings/roles/")) {
    return {
      title: crumbs([
        { label: "Workspace" },
        { label: "Members", href: "/settings/members" },
        { label: "Roles", href: "/settings/members?tab=roles" },
        { label: recordTitle ?? "Role" },
      ]),
    };
  }
  if (pathname.startsWith("/settings/members")) {
    return { title: crumbs([{ label: "Workspace" }, { label: "Members" }]) };
  }
  if (pathname.startsWith("/settings/academic-years/")) {
    return {
      title: crumbs([
        { label: "Workspace" },
        { label: terms.academicYear.many, href: "/settings/academic-years" },
        { label: recordTitle ?? terms.academicYear.one },
      ]),
    };
  }
  if (pathname.startsWith("/settings/academic-years")) {
    return { title: crumbs([{ label: "Workspace" }, { label: yearsLabel(terms) }]) };
  }
  if (pathname.startsWith("/settings/certificates")) {
    return { title: crumbs([{ label: "Workspace" }, { label: "Certificate templates" }]) };
  }
  if (pathname.startsWith("/settings/integrations")) {
    const list = { label: "Integrations", href: "/settings/integrations" };
    if (pathname.split("/")[3] === undefined)
      return { title: crumbs([{ label: "Workspace" }, { label: "Integrations" }]) };
    return {
      title: crumbs([{ label: "Workspace" }, list, { label: recordTitle ?? "Webhook" }]),
    };
  }
  if (pathname.startsWith("/settings/workflows")) {
    const id = pathname.split("/")[3];
    const list = { label: "Workflows", href: "/settings/workflows" };
    if (id === undefined)
      return { title: crumbs([{ label: "Workspace" }, { label: "Workflows" }]) };
    return {
      title: crumbs([{ label: "Workspace" }, list, { label: recordTitle ?? "Flow" }]),
    };
  }
  if (pathname.startsWith("/approvals")) {
    return {
      title: crumbs([
        { label: "My tasks", href: "/my-tasks" },
        { label: recordTitle ?? "Approval" },
      ]),
    };
  }
  if (pathname.startsWith("/settings/institution")) {
    return { title: crumbs([{ label: "Workspace" }, { label: "Institution" }]) };
  }
  if (pathname.startsWith("/settings/data")) {
    return { title: crumbs([{ label: "Workspace" }, { label: "Data & records" }]) };
  }
  if (pathname.startsWith("/settings/profile")) {
    return { title: crumbs([{ label: "Account" }, { label: "Profile" }]) };
  }
  if (pathname.startsWith("/settings/experience")) {
    return { title: crumbs([{ label: "Account" }, { label: "Experience" }]) };
  }
  if (pathname.startsWith("/settings/security")) {
    return { title: crumbs([{ label: "Account" }, { label: "Security" }]) };
  }
  if (pathname.startsWith("/settings")) {
    return { title: crumbs([{ label: "Settings" }]) };
  }
  return { title: "Home", icon: IconLayoutDashboard };
}
