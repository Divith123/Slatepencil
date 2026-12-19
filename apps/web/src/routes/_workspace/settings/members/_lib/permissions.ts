import {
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
  IconCircleOff,
  IconClipboard,
  IconDoor,
  IconEdit,
  IconEye,
  IconEyeOff,
  IconGift,
  IconKey,
  IconLayers,
  IconLock,
  IconMessage,
  IconMortarboard,
  IconPencilRuler,
  IconPenNib,
  IconQuestion,
  IconSchedule,
  IconSettings,
  IconShield,
  IconTask,
  IconTicket,
  IconTrash,
  IconUserPlus,
  IconUsers,
  type IconComponent,
  IconForkKnife,
  IconHeartHand,
  IconLayoutList,
  IconWallet,
  IconIdCard,
  IconSquareRoundedCheck,
} from "@repo/ui";
import type { Terms } from "@/lib/institution/terms";

export type RecordAction = "view" | "edit" | "delete";

/** The product modules in roadmap order, named as the sidebar names them for this institution. */
export const modulesFor = (terms: Terms): { id: string; label: string; icon: IconComponent }[] => [
  { id: "students", label: terms.person.many, icon: IconMortarboard },
  { id: "admissions", label: terms.admissions, icon: IconUserPlus },
  { id: "fees", label: "Fees", icon: IconBankCard },
  { id: "scholarships", label: terms.modules.financialAid, icon: IconGift },
  { id: "accounting", label: "Accounting", icon: IconCash },
  { id: "attendance", label: "Attendance", icon: IconTask },
  { id: "timetable", label: terms.modules.timetable, icon: IconSchedule },
  { id: "exams", label: terms.exam.many, icon: IconPencilRuler },
  { id: "homework", label: terms.modules.homework, icon: IconClipboard },
  { id: "staff", label: "Staff", icon: IconBriefcase },
  { id: "payroll", label: "Payroll & leave", icon: IconBill },
  { id: "library", label: "Library", icon: IconBook },
  { id: "transport", label: "Transport", icon: IconBus },
  { id: "hostel", label: terms.modules.residence, icon: IconBed },
  { id: "gate", label: "Gate & visitors", icon: IconDoor },
  { id: "pickups", label: "Who may collect", icon: IconKey },
  { id: "cards", label: "ID cards", icon: IconIdCard },
  { id: "scans", label: "Scanning cards", icon: IconSquareRoundedCheck },
  { id: "canteen", label: terms.modules.meals, icon: IconForkKnife },
  { id: "menus", label: "Menu & meal plans", icon: IconLayoutList },
  { id: "wallets", label: "Wallets & refunds", icon: IconWallet },
  { id: "diets", label: "Diet records", icon: IconHeartHand },
  { id: "communication", label: terms.notice.many, icon: IconAnnouncement },
  { id: "calendar", label: "Calendar", icon: IconCalendar },
  { id: "requests", label: "Requests", icon: IconTicket },
  { id: "certificates", label: "Certificates", icon: IconCertificate },
  { id: "curriculum", label: terms.modules.curriculum, icon: IconLayers },
  { id: "questions", label: "Question bank", icon: IconQuestion },
  { id: "forms", label: "Forms & surveys", icon: IconCheckbox },
  { id: "messages", label: "Messages", icon: IconMessage },
];

export const RECORD_ACTIONS: {
  id: RecordAction;
  label: string;
  /** Shown when the role may do it, and when it may not. */
  granted: IconComponent;
  revoked: IconComponent;
}[] = [
  { id: "view", label: "See", granted: IconEye, revoked: IconEyeOff },
  { id: "edit", label: "Edit", granted: IconEdit, revoked: IconCircleOff },
  { id: "delete", label: "Delete", granted: IconTrash, revoked: IconCircleOff },
];

export const SETTINGS_FLAGS: {
  id: string;
  label: string;
  description: string;
  icon: IconComponent;
}[] = [
  {
    id: "workspace",
    label: "Workspace",
    description: "Change the institution's profile and preferences",
    icon: IconSettings,
  },
  {
    id: "members",
    label: "Members",
    description: "Invite people, change roles and remove members",
    icon: IconUsers,
  },
  { id: "roles", label: "Roles", description: "See what each role can do", icon: IconLock },
  {
    id: "security",
    label: "Security",
    description: "Manage sign-in rules for the workspace",
    icon: IconShield,
  },
  {
    id: "signing",
    label: "Signing",
    description: "Issue and revoke certificates in the institution's name",
    icon: IconPenNib,
  },
];
