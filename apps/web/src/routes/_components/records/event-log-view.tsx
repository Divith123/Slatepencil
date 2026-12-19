import { useMemo } from "react";

import { IconAlignLeft, IconClock, IconTag, IconUser, Tag, Text } from "@repo/ui";

import { DataGrid } from "../data-grid/data-grid";
import type { GridColumn } from "../data-grid/grid-types";
import { OptionSelect } from "../forms/fields/option-select";
import { EmptyList } from "../lists/states/empty-list";
import { ListFallback } from "../lists/states/list-message";
import { useManagedList } from "../lists/managed/use-managed-list";
import { RecordListLayout, ViewName } from "./layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { stampOf } from "@/lib/time/stamps";

/** One line of a module's log: what happened, in a sentence, and who did it. */
export interface EventLine<Kind extends string> {
  id: string;
  at: string;
  kind: Kind;
  summary: string;
  actorName: string;
}

type TagColor = "gray" | "green" | "amber" | "red" | "sky";

const DEFAULT_FILTERS = { q: "", kind: "" };

/**
 * A module's log as a list: newest first, the kind of line coloured so the ones that matter stand
 * out when it is scanned, a filter by kind, and the sentence the module wrote when it happened.
 * A log is only ever read here: nothing on this screen edits or removes a line.
 */
export function EventLogView<Kind extends string>({
  name,
  storageKey,
  initial,
  kinds,
  labels,
  colors,
  emptyDescription,
  failure = "The log could not be loaded.",
  fetchPage,
}: {
  /** Names the log: "Gate log". */
  name: string;
  storageKey: string;
  initial: Page<EventLine<Kind>>;
  kinds: readonly Kind[];
  labels: Record<Kind, string>;
  colors: Record<Kind, TagColor>;
  emptyDescription: string;
  failure?: string;
  /** Reads a page, narrowed to one kind or, with an empty one, all of them. */
  fetchPage: (
    kind: Kind | "",
    offset: number,
    signal: AbortSignal,
  ) => Promise<Page<EventLine<Kind>>>;
}) {
  const { list, items, total, empty } = useManagedList<
    EventLine<Kind>,
    null,
    typeof DEFAULT_FILTERS
  >({
    initial,
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: ({ kind }, offset, signal) =>
      fetchPage(kinds.find((one) => one === kind) ?? "", offset, signal),
    failure,
  });
  const kind = kinds.find((one) => one === list.query.kind);

  const columns = useMemo<GridColumn<EventLine<Kind>>[]>(
    () => [
      {
        id: "at",
        label: "When",
        icon: <IconClock />,
        width: 150,
        primary: true,
        render: (one) => <Text weight="medium">{stampOf(one.at)}</Text>,
      },
      {
        id: "kind",
        label: "What",
        icon: <IconTag />,
        width: 190,
        render: (one) => (
          <Tag color={colors[one.kind]} weight="medium">
            {labels[one.kind]}
          </Tag>
        ),
      },
      {
        id: "summary",
        label: "Detail",
        icon: <IconAlignLeft />,
        width: 520,
        render: (one) => <Text>{one.summary}</Text>,
      },
      {
        id: "who",
        label: "By",
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (one) => <Text color="secondary">{one.actorName || "—"}</Text>,
      },
    ],
    [colors, labels],
  );

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList title="Nothing in the log yet" description={emptyDescription} />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${name} view`,
        start: (
          <ViewName
            name={kind === undefined ? "Everything" : labels[kind]}
            count={total.toLocaleString("en-US")}
          />
        ),
        details: (
          <OptionSelect
            size="sm"
            label="What happened"
            value={kind ?? null}
            noneLabel="Everything"
            options={kinds.map((one) => ({ value: one, label: labels[one] }))}
            onChange={(next) => list.setFilter("kind", next ?? "")}
          />
        ),
      }}
      panel={{ open: false, label: "Log", content: null }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="Nothing of that kind in the log." />
      ) : (
        <DataGrid
          label={name}
          storageKey={storageKey}
          columns={columns}
          rows={items}
          rowName={(one) => `${labels[one.kind]}, ${stampOf(one.at)}`}
          onEndReached={list.loadMore}
          pending={list.loading}
          total={total}
          noun={total === 1 ? "line" : "lines"}
        />
      )}
    </RecordListLayout>
  );
}
