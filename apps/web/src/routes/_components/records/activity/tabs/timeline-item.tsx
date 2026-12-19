import type { ReactNode } from "react";

import { Text, type IconComponent } from "@repo/ui";

import { relativeTime } from "@/lib/time/dates";

/**
 * One line of a timeline: the mark of what happened, what was said about it, and how long ago.
 * The record timeline and a request's timeline read the same way through it.
 */
export function TimelineItem({
  icon: Icon,
  at,
  children,
}: {
  icon: IconComponent;
  /** When it happened, as an ISO moment; the full time shows on hover. */
  at: string;
  children: ReactNode;
}) {
  return (
    <li className={"slatepencil-d_flex slatepencil-gap_2 slatepencil-py_1.5"}>
      <span
        aria-hidden
        className={
          "slatepencil-d_flex slatepencil-w_24px slatepencil-h_24px slatepencil-flex-sh_0 slatepencil-ai_center slatepencil-jc_center slatepencil-bdr_rounded slatepencil-bg-c_background.transparent.light"
        }
      >
        <Icon size="var(--t-icon-size-md)" color="var(--t-font-color-tertiary)" />
      </span>
      <div
        className={
          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_0.5"
        }
      >
        {children}
        <Text color="tertiary" title={new Date(at).toLocaleString()}>
          {relativeTime(at)}
        </Text>
      </div>
    </li>
  );
}
