import { useRouter } from "@/lib/nav";

import { formatMoney } from "@/lib/domain/money";
import type { AwardListDto, SchemeDto } from "@/lib/domain/scholarships";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useCurrency } from "@/lib/format/currency-context";
import { useAwardList } from "../../_lib/use-award-list";
import { AwardFilterChips, AwardFilters } from "./award-filters";
import { useAwardColumns } from "./award-columns";
import { NewAwardPanel } from "./new-award-panel";

/** Applications for scholarships: what waits for a decision, what is in force, and what it takes off fees. */
export function AwardsView({
  initial,
  schemes,
  canEdit,
}: {
  initial: AwardListDto;
  schemes: SchemeDto[];
  canEdit: boolean;
}) {
  const router = useRouter();
  const say = usePhrase();
  const currency = useCurrency();
  const list = useAwardList(initial);
  const columns = useAwardColumns();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);

  const { awards, total, counts, query } = list;
  const open = schemes.filter((one) => one.status === "open");
  const narrowed = Object.values(list.filters).some((value) => value !== "") || query.q !== "";
  const empty = total === 0 && !narrowed && !list.loading && !list.error;
  const canApply = canEdit && open.length > 0;

  return (
    <RecordListLayout
      actions={
        canApply ? (
          <NewRecordButton label="New application" onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        empty ? (
          schemes.length === 0 ? (
            <EmptyList
              mascot="bunny"
              title="No scholarships yet"
              description="Offer a scholarship first: what it gives, who may have it, and how far the money goes. Then people can be put forward for it."
              actions={[canEdit && { label: "Offer a scholarship", href: "/scholarships/schemes" }]}
            />
          ) : (
            <EmptyList
              mascot="redpanda"
              title="No applications yet"
              description={say(
                "Put a {person} forward for a scholarship with the reason they qualify. Someone else approves it, and the amount comes off their fees.",
              )}
              actions={[canApply && { label: "New application", onClick: () => setPanel("new") }]}
            />
          )
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            {
              label: "Waiting for a decision",
              value: counts.pending.toLocaleString("en-US"),
              hint: "A second person decides",
            },
            { label: "In force", value: counts.approved.toLocaleString("en-US") },
            {
              label: "Taken off fees",
              value: formatMoney(counts.awarded, currency),
              hint: "By awards in force",
            },
            {
              label: "Declined or taken back",
              value: (counts.rejected + counts.revoked).toLocaleString("en-US"),
            },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Applications view",
        start: <ViewName name="Applications" count={total.toLocaleString("en-US")} />,
        end: <AwardFilters list={list} schemes={schemes} />,
        details: narrowed ? <AwardFilterChips list={list} schemes={schemes} /> : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "New application",
        content:
          shown === "new" ? (
            <NewAwardPanel
              schemes={open}
              initialSchemeId={list.filters.schemeId || undefined}
              onClose={closePanel}
              onCreated={(created) => router.push(`/scholarships/${created.id}`)}
            />
          ) : null,
      }}
    >
      {awards.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={
            narrowed ? "No applications match these filters." : "There are no applications to show."
          }
        />
      ) : (
        <DataGrid
          label="Applications"
          storageKey="scholarship-awards"
          columns={columns}
          rows={awards}
          rowName={(row) => `${row.student.name}, ${row.schemeName}`}
          onOpen={(id) => router.push(`/scholarships/${id}`)}
          total={total}
          noun={total === 1 ? "application" : "applications"}
          hasMore={awards.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canApply ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
