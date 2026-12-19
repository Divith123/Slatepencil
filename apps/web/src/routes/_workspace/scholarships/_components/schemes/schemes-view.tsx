import { useRouter } from "@/lib/nav";
import { useMemo, useState } from "react";

import { formatMoney } from "@/lib/domain/money";
import type { SchemeDto } from "@/lib/domain/scholarships";
import { IconFilter, ViewBarPicker } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRecordPanel } from "@/lib/lists/record-list";
import { useCurrency } from "@/lib/format/currency-context";
import { SCHEME_STATUS } from "../../_lib/format";
import { NewSchemePanel } from "./new-scheme-panel";
import { useSchemeColumns } from "./scheme-columns";

const STATES = [
  { id: "", label: "Every scholarship" },
  { id: "open", label: SCHEME_STATUS.open.label },
  { id: "closed", label: SCHEME_STATUS.closed.label },
];

/** The scholarships on offer: what each gives, how many awards are in force, and how much of its budget is spent. */
export function SchemesView({ schemes, canEdit }: { schemes: SchemeDto[]; canEdit: boolean }) {
  const router = useRouter();
  const currency = useCurrency();
  const columns = useSchemeColumns();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);
  const [search, setSearch] = useState("");
  const [state, setState] = useState("");

  const rows = useMemo(() => {
    const words = search.trim().toLowerCase();
    return schemes.filter(
      (one) =>
        (state === "" || one.status === state) &&
        (words === "" ||
          one.name.toLowerCase().includes(words) ||
          one.funder.toLowerCase().includes(words)),
    );
  }, [schemes, search, state]);
  const narrowed = search.trim() !== "" || state !== "";

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="New scholarship" onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        schemes.length === 0 ? (
          <EmptyList
            mascot="bunny"
            title="No scholarships yet"
            description={
              canEdit
                ? "Offer one: what it gives, who qualifies, which fees it touches and the days it covers. Add a budget and a number of awards to keep it within what can be paid for."
                : "Scholarships appear here once they are offered."
            }
            actions={[canEdit && { label: "Offer a scholarship", onClick: () => setPanel("new") }]}
          />
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            {
              label: "Taking applications",
              value: String(schemes.filter((one) => one.status === "open").length),
            },
            {
              label: "Awards in force",
              value: String(schemes.reduce((sum, one) => sum + one.approved, 0)),
            },
            {
              label: "Taken off fees",
              value: formatMoney(
                schemes.reduce((sum, one) => sum + one.awarded, 0),
                currency,
              ),
              hint: "By awards in force",
            },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Scholarships view",
        start: <ViewName name="Scholarships" count={rows.length.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch label="Search scholarships" value={search} onChange={setSearch} />
            <ViewBarPicker
              label="State"
              title="State"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={STATES}
              value={state}
              active={state !== ""}
              onValueChange={(next) => setState(String(next))}
            />
          </>
        ),
        details:
          state !== "" ? (
            <FilterChip
              name="State"
              label={STATES.find((one) => one.id === state)?.label ?? state}
              onClear={() => setState("")}
            />
          ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "New scholarship",
        content:
          shown === "new" ? (
            <NewSchemePanel
              onClose={closePanel}
              onCreated={(created) => router.push(`/scholarships/schemes/${created.id}`)}
            />
          ) : null,
      }}
    >
      {rows.length === 0 ? (
        <ListMessage>
          {narrowed ? "No scholarships match these filters." : "There are none."}
        </ListMessage>
      ) : (
        <DataGrid
          label="Scholarships"
          storageKey="scholarship-schemes"
          columns={columns}
          rows={rows}
          rowName={(row) => row.name}
          onOpen={(id) => router.push(`/scholarships/schemes/${id}`)}
          total={rows.length}
          noun={rows.length === 1 ? "scholarship" : "scholarships"}
          onAdd={canEdit ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
