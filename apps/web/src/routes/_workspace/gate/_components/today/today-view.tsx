import { useCallback, useState } from "react";

import { Callout, Heading, Text } from "@repo/ui";

import type { GateTodayDto } from "@/lib/domain/gate";

import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { fetchToday } from "../../_lib/gate-api";
import { Handover } from "./handover";

/**
 * The officer's working screen: the day's figures, then the handover. The figures are read again
 * after each handover, so "children out" and "holds waiting" are always the current counts.
 */
export function TodayView({ initial, canWrite }: { initial: GateTodayDto; canWrite: boolean }) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const [today, setToday] = useState(initial);

  const refresh = useCallback(() => {
    fetchToday()
      .then(setToday)
      .catch(() => undefined);
  }, []);

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div className={"slatepencil-px_3 slatepencil-pt_3"}>
        <Heading level={1} size="lg">
          Gate
        </Heading>
        <Text color="tertiary">{today.day ? formatDate(today.day) : ""}</Text>
      </div>
      <StatStrip
        stats={[
          { label: "Visitors inside", value: String(today.inside) },
          { label: "Visits expected", value: String(today.expectedToday), hint: "Not yet arrived" },
          { label: "Handed over today", value: String(today.childrenOut), hint: "Not yet back" },
          {
            label: "Waiting for a supervisor",
            value: String(today.openHolds),
            hint: "Holds not yet decided",
          },
        ]}
      />
      {today.barredAttempts > 0 ? (
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Callout
            variant="error"
            width="full"
            title={`${today.barredAttempts} ${today.barredAttempts === 1 ? "attempt" : "attempts"} by someone barred to collect ${lower(terms.person.one)} today`}
            description="They were turned away. See Handovers, Today, for who and when."
          />
        </div>
      ) : null}
      {today.overstayed > 0 ? (
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Callout
            variant="warning"
            width="full"
            title={`${today.overstayed} ${today.overstayed === 1 ? "visitor is" : "visitors are"} still inside from an earlier day`}
            description="They were never signed out. Check the Visitors tab."
          />
        </div>
      ) : null}
      {canWrite ? (
        <div className={"slatepencil-p_3 slatepencil-max-w_640px slatepencil-w_100%"}>
          <Handover onChanged={refresh} />
        </div>
      ) : null}
    </div>
  );
}
