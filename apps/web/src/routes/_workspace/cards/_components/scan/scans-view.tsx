import { useMemo } from "react";

import {
  IconClock,
  IconDoor,
  IconIdCard,
  IconListCheck,
  IconUser,
  SegmentedControl,
  Tag,
  Text,
} from "@repo/ui";

import { DENIAL_LABELS, type ScanDto } from "@/lib/domain/cards";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { useFormatDate } from "@/lib/time/date-format-context";
import { clockOf } from "@/lib/time/stamps";
import { fetchScans } from "../../_lib/cards-api";

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", granted: "" };

async function fetchScanPage(
  { granted }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<ScanDto>> {
  const page = await fetchScans(
    { granted: granted === "true" || granted === "false" ? granted : "" },
    offset,
    PAGE,
    signal,
  );
  return { items: page.scans, total: page.total };
}

/** Everything scanned at the doors today, newest first, with the ones turned away easy to pick out. */
export function ScansView({
  initial,
}: {
  initial: { day: string; scans: ScanDto[]; total: number };
}) {
  const formatDate = useFormatDate();
  const { list, items, total, empty } = useManagedList<ScanDto, null, typeof DEFAULT_FILTERS>({
    initial: { items: initial.scans, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchScanPage,
    failure: "The scans could not be loaded.",
  });

  const columns = useMemo<GridColumn<ScanDto>[]>(
    () => [
      {
        id: "at",
        label: "Time",
        icon: <IconClock />,
        width: 90,
        primary: true,
        render: (scan) => <Text weight="medium">{clockOf(scan.at)}</Text>,
      },
      {
        id: "outcome",
        label: "Outcome",
        icon: <IconListCheck />,
        width: 210,
        render: (scan) =>
          scan.granted ? (
            <Tag color="green" weight="medium">
              Let in
            </Tag>
          ) : (
            <Tag color={scan.reason === "revoked" ? "red" : "amber"} weight="medium">
              {scan.reason ? DENIAL_LABELS[scan.reason] : "Turned away"}
            </Tag>
          ),
      },
      {
        id: "zone",
        label: "Door",
        icon: <IconDoor />,
        width: 150,
        render: (scan) => <Text>{scan.zoneName || "—"}</Text>,
      },
      {
        id: "card",
        label: "Card",
        icon: <IconIdCard />,
        width: 120,
        render: (scan) => <Text>{scan.cardLabel ?? "Unknown"}</Text>,
      },
      {
        id: "holder",
        label: "Held by",
        icon: <IconUser />,
        width: 200,
        render: (scan) => <Text>{scan.holderName || "—"}</Text>,
      },
      {
        id: "by",
        label: "Scanned by",
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (scan) => <Text color="secondary">{scan.actorName || "—"}</Text>,
      },
    ],
    [],
  );

  const granted = list.query.granted;

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            title="Nothing scanned today"
            description="Every card scanned at a door shows here, whether it opened or not, and a card that is not one of ours is recorded too."
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Scans view",
        start: (
          <ViewName
            name={`Scans, ${initial.day ? formatDate(initial.day) : "today"}`}
            count={total.toLocaleString("en-US")}
          />
        ),
        details: (
          <SegmentedControl
            aria-label="Which scans"
            value={granted === "" ? "all" : granted}
            onValueChange={(next) => list.setFilter("granted", next === "all" ? "" : next)}
            options={[
              { value: "all", label: "All" },
              { value: "true", label: "Let in" },
              { value: "false", label: "Turned away" },
            ]}
          />
        ),
      }}
      panel={{ open: false, label: "Scan", content: null }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No scans of that kind today." />
      ) : (
        <DataGrid
          label="Scans"
          storageKey="cards-scans"
          columns={columns}
          rows={items}
          rowName={(scan) => `${clockOf(scan.at)}, ${scan.holderName || "unknown card"}`}
          onEndReached={list.loadMore}
          pending={list.loading}
          total={total}
          noun={total === 1 ? "scan" : "scans"}
        />
      )}
    </RecordListLayout>
  );
}
