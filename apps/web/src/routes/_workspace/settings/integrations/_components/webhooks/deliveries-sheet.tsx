import { useMemo, useState } from "react";

import type { DeliveryDto } from "@/lib/domain/integrations";
import { Button, IconAlignLeft, IconClock, IconTarget, Section, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { usePhrase } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchDeliveries } from "../../_lib/integrations-api";
import { eventText } from "../../_lib/labels";
import { DeliveryDialog } from "./delivery-dialog";
import { DeliveryStatusTag } from "../status-tags";

const VIEWS = [
  { value: "", label: "Every delivery" },
  { value: "pending", label: "Being tried" },
  { value: "delivered", label: "Delivered" },
  { value: "failed", label: "Failed" },
];

/** What was sent to a webhook, newest first, with each delivery's attempts a click away. */
export function DeliveriesSheet({
  hookId,
  active,
  rows,
  total,
  onChange,
}: {
  hookId: string;
  /** Whether the webhook is sending, which a resend needs. */
  active: boolean;
  rows: DeliveryDto[];
  total: number;
  onChange: (rows: DeliveryDto[], total: number) => void;
}) {
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [view, setView] = useState("");
  const [open, setOpen] = useState<DeliveryDto | null>(null);

  const load = (status: string, offset: number) =>
    runBusy(async () => {
      try {
        const page = await fetchDeliveries(hookId, { status, offset });
        onChange(offset === 0 ? page.deliveries : [...rows, ...page.deliveries], page.total);
      } catch (failure) {
        fail(failure);
      }
    });

  const columns = useMemo<GridColumn<DeliveryDto>[]>(
    () => [
      {
        id: "event",
        label: "Event",
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (row) => say(eventText(row.type)),
      },
      {
        id: "state",
        label: "State",
        icon: <IconTarget />,
        width: 130,
        render: (row) => <DeliveryStatusTag status={row.status} />,
      },
      {
        id: "answer",
        label: "Answer",
        icon: <IconAlignLeft />,
        width: 260,
        tone: "secondary",
        render: (row) => row.error || (row.responseStatus ? `Answered ${row.responseStatus}` : ""),
      },
      {
        id: "attempts",
        label: "Attempts",
        icon: <IconClock />,
        width: 100,
        tone: "secondary",
        render: (row) => String(row.attempts),
      },
      {
        id: "at",
        label: "When",
        icon: <IconClock />,
        width: 130,
        tone: "secondary",
        render: (row) => relativeTime(row.createdAt),
      },
    ],
    [say],
  );

  return (
    <Section.Root>
      <Section.Header
        title="Deliveries"
        description="Each message sent, and each attempt at it. They are kept for 30 days."
      />
      <div className={"slatepencil-w_200px"}>
        <OptionSelect
          label="Show"
          value={view}
          options={VIEWS}
          onChange={(next) => {
            setView(next ?? "");
            void load(next ?? "", 0);
          }}
        />
      </div>
      {rows.length === 0 ? (
        <Text color="secondary">
          {view === "" ? "Nothing has been sent yet." : "No delivery matches."}
        </Text>
      ) : (
        <>
          <DataGrid
            label="Deliveries"
            storageKey="integration-deliveries"
            columns={columns}
            rows={rows}
            rowName={(row) => row.eventId}
            onOpen={(id) => setOpen(rows.find((one) => one.id === id) ?? null)}
            total={total}
            noun={total === 1 ? "delivery" : "deliveries"}
          />
          {rows.length < total ? (
            <div>
              <Button loading={busy} onClick={() => void load(view, rows.length)}>
                Show more
              </Button>
            </div>
          ) : null}
        </>
      )}
      <DeliveryDialog
        hookId={hookId}
        delivery={open}
        canResend={active}
        onClose={() => setOpen(null)}
        onResent={(copy) => onChange([copy, ...rows], total + 1)}
      />
    </Section.Root>
  );
}
