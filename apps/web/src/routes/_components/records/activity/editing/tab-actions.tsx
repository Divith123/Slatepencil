import type { ReactNode } from "react";

/** The one button a tab offers once it has something in it, at the end of the row above the list. */
export function TabActions({ children }: { children: ReactNode }) {
  return <div className={"slatepencil-d_flex slatepencil-jc_flex-end"}>{children}</div>;
}
