import {
  IconBriefcase,
  IconCalendar,
  IconCash,
  IconClock,
  IconHeartHand,
  IconUser,
} from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "leave", label: "Leave", icon: IconCalendar, href: "/payroll" },
  { id: "time", label: "Time", icon: IconClock, href: "/payroll/time" },
  { id: "structures", label: "Salaries", icon: IconBriefcase, href: "/payroll/structures" },
  { id: "runs", label: "Pay runs", icon: IconCash, href: "/payroll/runs" },
  { id: "claims", label: "Claims", icon: IconHeartHand, href: "/payroll/claims" },
  { id: "my", label: "My pay", icon: IconUser, href: "/payroll/my" },
] as const;

export function PayrollTabs() {
  return <RouteTabs label="Payroll" tabs={TABS} />;
}
