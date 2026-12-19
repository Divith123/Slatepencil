import type { MascotName } from "@repo/ui";

import { EmptyList, type EmptyAction } from "@/routes/_components/lists/states/empty-list";

/**
 * What a portal page shows while it has nothing: the shared empty block, given room of its own so
 * it sits in the middle of the page whether the page is a column of sections or one wide grid.
 */
export function PortalEmpty({
  mascot,
  title,
  description,
  actions,
}: {
  mascot: MascotName;
  title: string;
  description: string;
  actions?: (EmptyAction | false)[];
}) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_320px slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center slatepencil-p_6"
      }
    >
      <EmptyList mascot={mascot} title={title} description={description} actions={actions} />
    </div>
  );
}
