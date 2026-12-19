import type { ReactNode } from "react";

import { ModuleContent } from "./module-content";

/**
 * The frame of a module (who may enter is checked by the layout's loader, `requireModule`). `header` stays above the module's pages while they change, such as its tabs.
 */
export function ModuleFrame({ header, children }: { header?: ReactNode; children: ReactNode }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      {header}
      <ModuleContent>{children}</ModuleContent>
    </div>
  );
}
