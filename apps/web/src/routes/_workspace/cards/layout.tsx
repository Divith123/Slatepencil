import { requireModule } from "@/routes/_components/layout/module/module-gate";
import { createFileRoute } from "@tanstack/react-router";
import { Outlet } from "@tanstack/react-router";
import type { ReactNode } from "react";

import { ModuleFrame } from "@/routes/_components/layout/module/module-frame";
import { CardsTabs } from "./_components/cards-tabs";

/**
 * The frame of the cards. Anyone who may scan a card may be here, which includes those who hold
 * the scanner and nothing else; each tab and page then asks for what it needs.
 */
function CardsLayout({ children }: { children: ReactNode }) {
  return <ModuleFrame header={<CardsTabs />}>{children}</ModuleFrame>;
}

export const Route = createFileRoute("/_workspace/cards")({
  loader: () => requireModule("scans.view"),
  component: () => (
    <CardsLayout>
      <Outlet />
    </CardsLayout>
  ),
});
