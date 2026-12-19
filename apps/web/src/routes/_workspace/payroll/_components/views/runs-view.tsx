import { useState } from "react";

import { Dialog, IconCalendar, IconCash, IconContacts, IconTask } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";

import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";

import { useRecordPanel } from "@/lib/lists/record-list";

import { formatMoney } from "@/lib/domain/money";
import type { PayRunSummary } from "@/lib/domain/payroll";

import { MONTH_NAMES } from "../../_lib/types";
import { PrepareDialog } from "../dialogs/run-dialogs";
import { RunPanel } from "../panels/run-panel";
import { RunStatusTag } from "../status-tag";

import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";

/** The payroll office's pay runs page: the month prepared, signed by three hands, then posted. */
export function RunsView({
  initialRuns,
  currency,
  canEdit,
}: {
  canEdit: boolean;
  initialRuns: PayRunSummary[];
  currency: string;
}) {
  const [runs, setRuns] = useState(initialRuns);
  const [preparing, setPreparing] = useState(false);
  const { panel, setPanel, closePanel } = useRecordPanel<string | null>(null);

  const runChanged = (run: PayRunSummary) =>
    setRuns((rows) => rows.map((one) => (one.id === run.id ? run : one)));

  const columns: GridColumn<PayRunSummary>[] = [
    {
      id: "period",
      sortKey: "period",
      label: "Period",
      icon: <IconCalendar />,
      width: 200,
      primary: true,
      render: (row) => `${MONTH_NAMES[row.month] ?? row.month} ${row.year}`,
    },
    {
      id: "status",
      sortKey: "status",
      label: "Status",
      icon: <IconTask />,
      width: 150,
      render: (row) => <RunStatusTag status={row.status} />,
    },
    {
      id: "people",
      sortKey: "people",
      label: "Staff members",
      icon: <IconContacts />,
      width: 140,
      render: (row) => row.people.toLocaleString("en-US"),
    },
    {
      id: "gross",
      sortKey: "gross",
      label: "Gross pay",
      icon: <IconCash />,
      width: 160,
      render: (row) => formatMoney(row.gross, currency),
    },
    {
      id: "deductions",
      sortKey: "deductions",
      label: "Deductions",
      icon: <IconCash />,
      width: 160,
      render: (row) => formatMoney(row.deductions, currency),
    },
    {
      id: "net",
      sortKey: "net",
      label: "Net pay",
      icon: <IconCash />,
      width: 160,
      render: (row) => formatMoney(row.net, currency),
    },
  ];

  const sorted = useLocalSort(
    runs,
    {
      period: (row) => row.year * 12 + row.month,
      status: (row) => row.status,
      people: (row) => row.people,
      gross: (row) => row.gross,
      deductions: (row) => row.deductions,
      net: (row) => row.net,
    },
    "period",
  );

  return (
    <>
      <RecordListLayout
        actions={
          canEdit ? (
            <NewRecordButton label="Prepare a run" onClick={() => setPreparing(true)} />
          ) : undefined
        }
        empty={
          runs.length === 0 ? (
            <EmptyList
              mascot="raccoon"
              title="No pay runs yet"
              description="Prepare a month and the payslips are drawn from the salaries and approved leave on file."
            />
          ) : undefined
        }
        viewBar={{
          "aria-label": "Pay runs view",
          start: <ViewName name="Pay runs" count={runs.length.toLocaleString("en-US")} />,
        }}
        panel={{
          open: panel !== null,
          label: "Pay run",
          content:
            panel !== null ? (
              <RunPanel
                key={panel}
                canEdit={canEdit}
                runId={panel}
                currency={currency}
                onRunChanged={runChanged}
                onDeleted={(id) => {
                  setRuns((rows) => rows.filter((one) => one.id !== id));
                  closePanel();
                }}
                onClose={closePanel}
              />
            ) : null,
        }}
      >
        <DataGrid
          label="Pay runs"
          storageKey="payroll-runs"
          columns={columns}
          rows={sorted.rows}
          {...sorted.sorting}
          rowName={(row) => `${MONTH_NAMES[row.month]} ${row.year}`}
          openId={panel}
          onOpen={setPanel}
          total={runs.length}
          noun={runs.length === 1 ? "pay run" : "pay runs"}
        />
      </RecordListLayout>

      <Dialog.Presence>
        {preparing ? (
          <PrepareDialog
            key="PrepareDialog"
            existing={runs}
            onSaved={(saved) => {
              setRuns((rows) => [saved.run, ...rows]);
              setPanel(saved.run.id);
              setPreparing(false);
            }}
            onClose={() => setPreparing(false)}
          />
        ) : null}
      </Dialog.Presence>
    </>
  );
}
