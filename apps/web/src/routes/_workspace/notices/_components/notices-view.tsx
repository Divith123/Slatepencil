import { useState } from "react";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { lower, withArticle } from "@/lib/institution/terms";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchNotices, removeNotice } from "../_lib/notices-api";
import {
  STATUS_LABELS,
  type Notice,
  type NoticeAudience,
  type NoticeSort,
  type NoticeStatus,
} from "../_lib/types";
import { AudienceButton, SortButton, StatusButton } from "./notice-controls";
import { NewNoticePanel } from "./new-notice-panel";
import { NoticePanel } from "./notice-panel";
import { NoticesTable } from "./notices-table";
import { useAudienceLabels } from "../_lib/use-audience";
import type { SchoolClass } from "@/lib/directory/classes";

type Panel = { kind: "record"; id: string } | { kind: "new" };

const DEFAULT_FILTERS: {
  status: NoticeStatus | "";
  audience: NoticeAudience | "";
  sort: NoticeSort;
} = {
  status: "",
  audience: "",
  sort: "newest",
};

export function NoticesView({
  initial,
  classes,
  canWrite,
  initialOpenId,
}: {
  initial: { notices: Notice[]; total: number };
  classes: SchoolClass[];
  canWrite: boolean;
  initialOpenId?: string;
}) {
  const audienceLabels = useAudienceLabels();
  const terms = useTerms();
  const list = usePagedList({
    initial: { items: initial.notices, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchNotices,
    failure: `The ${lower(terms.notice.many)} could not be loaded.`,
  });
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(
    initialOpenId ? { kind: "record", id: initialOpenId } : null,
  );
  const [fetched, setFetched] = useState<Notice | null>(null);

  const removal = useRemoval<Notice>({
    remove: (item) => removeNotice(item.id),
    onRemoved: (item) => {
      list.remove([item.id]);
      if (panel?.kind === "record" && panel.id === item.id) setPanel(null);
    },
  });

  const { items, total, query } = list;
  const filtered = query.q !== "" || query.status !== "" || query.audience !== "";
  const empty = total === 0 && !filtered && !list.loading;
  const open =
    shown?.kind === "record"
      ? (items.find((item) => item.id === shown.id) ??
        (fetched?.id === shown.id ? fetched : undefined))
      : undefined;

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton
            label={`New ${lower(terms.notice.one)}`}
            onClick={() => setPanel({ kind: "new" })}
          />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="radio"
            title={`No ${lower(terms.notice.many)} yet`}
            description={
              canWrite
                ? `Write a ${lower(terms.notice.one)} for staff, or for ${lower(terms.guardian.many)} of some or all ${lower(terms.group.many)}.`
                : `${terms.notice.many} appear here once they are published.`
            }
            actions={[
              canWrite && {
                label: `Write ${withArticle(terms.notice.one)}`,
                onClick: () => setPanel({ kind: "new" }),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.notice.many} view`,
        start: (
          <ViewName
            name={`All ${lower(terms.notice.many)}`}
            count={total.toLocaleString("en-US")}
          />
        ),
        end: (
          <>
            <RecordSearch
              label={`Search ${lower(terms.notice.many)}`}
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <StatusButton
              value={list.filters.status}
              onChange={(next) => list.setFilter("status", next)}
            />
            <AudienceButton
              value={list.filters.audience}
              onChange={(next) => list.setFilter("audience", next)}
            />
            <SortButton
              value={list.filters.sort}
              onChange={(next) => list.setFilter("sort", next)}
            />
          </>
        ),
        details:
          query.status !== "" || query.audience !== "" ? (
            <>
              {query.status !== "" ? (
                <FilterChip
                  name="Status"
                  label={STATUS_LABELS[query.status]}
                  onClear={() => list.setFilter("status", "")}
                />
              ) : null}
              {query.audience !== "" ? (
                <FilterChip
                  name="For"
                  label={audienceLabels[query.audience]}
                  onClear={() => list.setFilter("audience", "")}
                />
              ) : null}
            </>
          ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "new" ? `New ${lower(terms.notice.one)}` : terms.notice.one,
        content:
          shown?.kind === "new" ? (
            <NewNoticePanel
              classes={classes}
              onClose={closePanel}
              onCreated={(created) => {
                setFetched(created);
                void list.reload();
                setPanel({ kind: "record", id: created.id });
              }}
            />
          ) : open ? (
            <NoticePanel
              key={open.id}
              notice={open}
              classes={classes}
              onChanged={(next) => {
                setFetched(next);
                list.patch(next);
              }}
              onDelete={() => removal.ask(open)}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        `Delete ${lower(terms.notice.one)}`,
        (item) =>
          `"${item.title}" will be deleted${item.status === "published" ? ", and nobody will see it any more" : ""}.`,
        "Delete",
      )}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={`No ${lower(terms.notice.many)} match this search.`}
        />
      ) : (
        <NoticesTable
          notices={items}
          total={total}
          noun={lower(terms.notice.many)}
          openId={panel?.kind === "record" ? panel.id : null}
          hasMore={items.length < total}
          pending={list.loading}
          onOpen={(id) => setPanel({ kind: "record", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
