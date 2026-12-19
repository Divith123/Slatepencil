import { useRouterState } from "@tanstack/react-router";

import { ProgressBar } from "@repo/ui";

import { useLoader } from "@/lib/loading/use-loader";

/**
 * The line along the top while a move to another screen takes over a second. The first load of the
 * page is not drawn here: `resolvedLocation` is unset until it ends, and `index.html` covers it.
 */
export function RouteLoader() {
  const loaded = useRouterState({ select: (state) => state.resolvedLocation !== undefined });
  const loading = useRouterState({ select: (state) => state.isLoading });
  const { phase, value } = useLoader(loaded && loading);

  if (phase === "hidden") return null;
  return (
    <div
      className={
        phase === "finishing"
          ? "slatepencil-pos_fixed slatepencil-top_0 slatepencil-left_0 slatepencil-right_0 slatepencil-z_100 slatepencil-pointer-events_none slatepencil-trs_opacity_{durations.short}_{easings.outPractical}_{durations.short} slatepencil-op_0"
          : "slatepencil-pos_fixed slatepencil-top_0 slatepencil-left_0 slatepencil-right_0 slatepencil-z_100 slatepencil-pointer-events_none slatepencil-trs_opacity_{durations.short}_{easings.outPractical}_{durations.short} slatepencil-op_1"
      }
    >
      <ProgressBar
        value={value}
        size="sm"
        barColor="var(--t-accent-accent9)"
        ariaLabel="Loading the next screen"
      />
    </div>
  );
}
