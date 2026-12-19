import { useEffect, useState } from "react";

import { Dialog, IconCalendar, IconCash, IconContacts, SidePanel, Text } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney } from "@/lib/domain/money";
import type { CurrentSalary, SalaryStructure } from "@/lib/domain/payroll";
import { fetchSalaryVersions, fetchStaffOptions } from "../../_lib/payroll-api";
import type { StaffOption } from "../../_lib/payroll-api";
import { SalaryDialog } from "../dialogs/salary-dialog";

import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";

/** The payroll office's salaries page: what each person is paid now, and the versions behind it. */
export function StructuresView({
  initialStaff,
  currency,
  canEdit,
}: {
  canEdit: boolean;
  initialStaff: CurrentSalary[];
  currency: string;
}) {
  const fail = useFailureToast();
  const formatDate = useFormatDate();
  const [staff, setStaff] = useState(initialStaff);
  const [people, setPeople] = useState<StaffOption[]>([]);
  const [creating, setCreating] = useState(false);
  const [reading, setReading] = useState<CurrentSalary | null>(null);
  const [versions, setVersions] = useState<SalaryStructure[] | null>(null);

  useEffect(() => {
    let current = true;
    fetchStaffOptions()
      .then((found) => {
        if (current) setPeople(found);
      })
      .catch((failure) => {
        if (current) fail(failure);
      });
    return () => {
      current = false;
    };
  }, [fail]);

  const readingId = reading?.staffId;
  useEffect(() => {
    if (!readingId) return;
    let current = true;
    fetchSalaryVersions(readingId)
      .then((loaded) => {
        if (current) setVersions(loaded.versions);
      })
      .catch((failure) => {
        if (current) {
          fail(failure);
          setReading(null);
        }
      });
    return () => {
      current = false;
    };
  }, [readingId, fail]);

  const rows = staff.map((person) => ({ ...person, id: person.staffId }));
  const columns: GridColumn<(typeof rows)[number]>[] = [
    {
      id: "staff",
      sortKey: "staff",
      label: "Staff member",
      icon: <IconContacts />,
      width: 240,
      primary: true,
      render: (row) => row.staffName,
    },
    {
      id: "basic",
      sortKey: "basic",
      label: "Basic pay",
      icon: <IconCash />,
      width: 160,
      render: (row) =>
        row.structure ? formatMoney(row.structure.basicAmount, currency) : "Not set",
    },
    {
      id: "allowances",
      label: "Allowances",
      icon: <IconCash />,
      width: 160,
      render: (row) =>
        row.structure
          ? formatMoney(
              row.structure.components
                .filter((part) => part.kind === "allowance")
                .reduce((sum, part) => sum + part.amount, 0),
              currency,
            )
          : "—",
    },
    {
      id: "deductions",
      label: "Deductions",
      icon: <IconCash />,
      width: 160,
      render: (row) =>
        row.structure
          ? formatMoney(
              row.structure.components
                .filter((part) => part.kind === "deduction")
                .reduce((sum, part) => sum + part.amount, 0),
              currency,
            )
          : "—",
    },
    {
      id: "from",
      sortKey: "from",
      label: "Effective from",
      icon: <IconCalendar />,
      width: 150,
      render: (row) => (row.structure ? formatDate(row.structure.effectiveFrom) : "—"),
    },
  ];

  const sorted = useLocalSort(
    rows,
    {
      staff: (row) => row.staffName,
      basic: (row) => row.structure?.basicAmount ?? null,
      from: (row) => row.structure?.effectiveFrom ?? null,
    },
    "staff",
  );

  return (
    <>
      <RecordListLayout
        actions={
          canEdit ? (
            <NewRecordButton
              disabled={people.length === 0}
              label="New salary"
              onClick={() => setCreating(true)}
            />
          ) : undefined
        }
        empty={
          staff.length === 0 ? (
            <EmptyList
              mascot="raccoon"
              title="No staff salaries yet"
              description="Add staff members, then set their basic pay, allowances and deductions."
              actions={[{ label: "View staff", href: "/staff" }]}
            />
          ) : undefined
        }
        viewBar={{
          "aria-label": "Salaries view",
          start: <ViewName name="Salaries" count={staff.length.toLocaleString("en-US")} />,
        }}
        panel={{
          open: reading !== null,
          label: "Salary history",
          content: reading ? (
            <>
              <RecordPanelTopBar
                chip={<Text weight="medium">Salary history</Text>}
                onClose={() => setReading(null)}
              />
              <SidePanel.Body>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_6 slatepencil-p_3"
                  }
                >
                  <Text weight="medium">{reading.staffName}</Text>
                  {versions === null ? (
                    <Text color="tertiary" render={<output />}>
                      Loading salary history…
                    </Text>
                  ) : versions.length === 0 ? (
                    <Text color="tertiary">No salary set yet.</Text>
                  ) : (
                    versions.map((one) => (
                      <div
                        key={one.id}
                        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                      >
                        <Text weight="medium">{`From ${formatDate(one.effectiveFrom)}`}</Text>
                        <Text>{`Basic pay: ${formatMoney(one.basicAmount, currency)}`}</Text>
                        {one.components.map((part, index) => (
                          <Text
                            key={index}
                            color="secondary"
                          >{`${part.kind === "allowance" ? "+" : "−"} ${part.label}: ${formatMoney(part.amount, currency)}`}</Text>
                        ))}
                      </div>
                    ))
                  )}
                </div>
              </SidePanel.Body>
            </>
          ) : null,
        }}
      >
        <DataGrid
          label="Salaries"
          storageKey="payroll-salaries"
          columns={columns}
          rows={sorted.rows}
          {...sorted.sorting}
          rowName={(row) => row.staffName}
          openId={reading?.staffId}
          onOpen={(id) => {
            setVersions(null);
            setReading(staff.find((row) => row.staffId === id) ?? null);
          }}
          total={staff.length}
          noun={staff.length === 1 ? "staff member" : "staff members"}
        />
      </RecordListLayout>

      <Dialog.Presence>
        {creating ? (
          <SalaryDialog
            key="SalaryDialog"
            currency={currency}
            people={people}
            onSaved={(saved) => {
              setStaff(saved.staff);
              setCreating(false);
            }}
            onClose={() => setCreating(false)}
          />
        ) : null}
      </Dialog.Presence>
    </>
  );
}
