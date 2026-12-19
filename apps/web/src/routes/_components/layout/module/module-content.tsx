import { usePathname } from "@/lib/nav";
import { type ReactNode } from "react";

/**
 * Wraps the changing content of a module. Keyed on the pathname so React
 * remounts it on every tab switch, replaying the fade-in entrance and
 * eliminating the instant flash between the old content and the skeleton.
 */
export function ModuleContent({ children }: { children: ReactNode }) {
  const pathname = usePathname();

  return (
    <div
      key={pathname}
      className={
        "slatepencil-d_flex slatepencil-min-h_0 slatepencil-flex_1 slatepencil-flex-d_column slatepencil-anim_moduleContentIn_{durations.medium}_{easings.outPractical}_both [@media_(prefers-reduced-motion:_reduce)]:slatepencil-anim_none"
      }
    >
      {children}
    </div>
  );
}
