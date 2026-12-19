import { IconFile, IconLayers, IconQuestion } from "@repo/ui";

import { RouteTabs } from "@/routes/_components/layout/module/route-tabs";

const TABS = [
  { id: "questions", label: "Questions", icon: IconQuestion, href: "/questions" },
  { id: "blueprints", label: "Blueprints", icon: IconLayers, href: "/questions/blueprints" },
  { id: "papers", label: "Papers", icon: IconFile, href: "/questions/papers" },
] as const;

export function QuestionsTabs() {
  return <RouteTabs label="Question bank" tabs={TABS} />;
}
