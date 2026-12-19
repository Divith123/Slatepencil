import { createFileRoute } from "@tanstack/react-router";
import { loadLayout, PageOutput } from "@/lib/route/page";

import type { ReactNode } from "react";

import { ChildTabs } from "../../../_components/child/child-tabs";

/** The frame of one child's pages: the tabs stay while the section changes. */
async function ChildLayout({
  children,
  params,
}: {
  children: ReactNode;
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <ChildTabs id={id} />
      {children}
    </div>
  );
}

export const Route = createFileRoute("/portal/_shell/children/$id")({
  loader: ({ params }) => loadLayout(ChildLayout, { params }),
  component: PageOutput,
});
