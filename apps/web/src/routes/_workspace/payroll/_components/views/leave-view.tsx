import { useState } from "react";

import {
  Dialog,
  Button,
  IconCalendar,
  IconContacts,
  IconTag,
  IconTask,
  SidePanel,
  Text,
  useToast,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { DecisionFooter } from "../decision-footer";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import type { LeaveRequest, LeaveType } from "@/lib/domain/payroll";
import { cancelLeaveRequest, decideLeaveRequest } from "../../_lib/payroll-api";
import { LEAVE_STATUS_LABELS } from "../../_lib/types";
import { LeaveTypeDialog } from "../dialogs/leave-type-dialog";
import { LeaveStatusTag } from "../status-tag";

import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";

import { LeaveTypesDialog } from "../dialogs/leave-types-dialog";
export function LeaveView({
  initialTypes,
  initialRequests,
  canEdit,
}: {
  initialTypes: LeaveType[];
  initialRequests: LeaveRequest[];
  canEdit: boolean;
}) {
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const formatDate = useFormatDate();
  const [types, setTypes] = useState(initialTypes);
  const [requests, setRequests] = useState(initialRequests);
  const [editingType, setEditingType] = useState<LeaveType | null | undefined>(undefined);
  const [managingTypes, setManagingTypes] = useState(false);
  const [reading, setReading] = useState<LeaveRequest | null>(null);
  const [taking, setTaking] = useState<LeaveRequest | null>(null);
  const [busy, runBusy] = useBusy();

  function decide(request: LeaveRequest, decision: "approved" | "rejected") {
    void runBusy(async () => {
      try {
        const { request: decided } = await decideLeaveRequest(request.id, decision, "");
        setRequests((rows) => rows.map((one) => (one.id === decided.id ? decided : one)));
        setReading(decided);
        enqueueToast({
          variant: "success",
          children: decision === "approved" ? "The leave is approved." : "The ask is declined.",
          duration: 3000,
        });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  function takeBack() {
    if (!taking) return;
    void runBusy(async () => {
      try {
        await cancelLeaveRequest(taking.id);
        setRequests((rows) =>
          rows.map((one) => (one.id === taking.id ? { ...one, status: "cancelled" } : one)),
        );
        setTaking(null);
        setReading(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  function newType() {
    setEditingType(null);
  }

  const columns: GridColumn<LeaveRequest>[] = [
    {
      id: "staff",
      sortKey: "staff",
      label: "Staff member",
      icon: <IconContacts />,
      width: 220,
      primary: true,
      render: (row) => row.staffName,
    },
    {
      id: "type",
      sortKey: "type",
      label: "Leave type",
      icon: <IconTag />,
      width: 170,
      render: (row) => row.typeName,
    },
    {
      id: "from",
      sortKey: "from",
      label: "From",
      icon: <IconCalendar />,
      width: 140,
      render: (row) => formatDate(row.fromDate),
    },
    {
      id: "to",
      sortKey: "to",
      label: "To",
      icon: <IconCalendar />,
      width: 140,
      render: (row) => formatDate(row.toDate),
    },
    {
      id: "days",
      sortKey: "days",
      label: "Days",
      icon: <IconCalendar />,
      width: 90,
      render: (row) => String(row.days),
    },
    {
      id: "status",
      sortKey: "status",
      label: "Status",
      icon: <IconTask />,
      width: 150,
      render: (row) => <LeaveStatusTag status={row.status} />,
    },
  ];

  const sorted = useLocalSort(
    requests,
    {
      staff: (row) => row.staffName,
      type: (row) => row.typeName,
      from: (row) => row.fromDate,
      to: (row) => row.toDate,
      days: (row) => row.days,
      status: (row) => row.status,
    },
    "staff",
  );

  return (
    <>
      <RecordListLayout
        actions={
          <>
            <Button onClick={() => setManagingTypes(true)}>Leave types</Button>
            {canEdit ? <NewRecordButton label="New leave type" onClick={newType} /> : null}
          </>
        }
        empty={
          requests.length === 0 ? (
            <EmptyList
              mascot="raccoon"
              title="No leave requests yet"
              description="Staff leave requests appear here for review."
              actions={[
                canEdit && types.length === 0 && { label: "Add a leave type", onClick: newType },
              ]}
            />
          ) : undefined
        }
        viewBar={{
          "aria-label": "Leave requests view",
          start: <ViewName name="Leave requests" count={requests.length.toLocaleString("en-US")} />,
        }}
        panel={{
          open: reading !== null,
          label: "Leave request",
          content: reading ? (
            <>
              <RecordPanelTopBar
                chip={<Text weight="medium">Leave request</Text>}
                onClose={() => setReading(null)}
              />
              <SidePanel.Body>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"
                  }
                >
                  <LeaveStatusTag status={reading.status} />
                  <Text weight="medium">{reading.staffName}</Text>
                  <Text>{`${reading.typeName}: ${formatDate(reading.fromDate)} to ${formatDate(reading.toDate)} (${reading.days} ${reading.days === 1 ? "day" : "days"})`}</Text>
                  {reading.reason ? <Text color="secondary">{reading.reason}</Text> : null}
                  <Text color="tertiary">{`Requested by ${reading.requestedByName || "the staff member"}.`}</Text>
                  {reading.decidedAt ? (
                    <Text color="tertiary">{`${LEAVE_STATUS_LABELS[reading.status]} by ${reading.decidedByName}${reading.decisionNote ? `: ${reading.decisionNote}` : ""}.`}</Text>
                  ) : null}
                </div>
              </SidePanel.Body>
              {canEdit && reading.status === "pending" ? (
                <DecisionFooter
                  busy={busy}
                  onTakeBack={() => setTaking(reading)}
                  onDecide={(decision) => decide(reading, decision)}
                />
              ) : null}
            </>
          ) : null,
        }}
      >
        <DataGrid
          label="Leave requests"
          storageKey="payroll-leave"
          columns={columns}
          rows={sorted.rows}
          {...sorted.sorting}
          rowName={(row) => row.staffName}
          openId={reading?.id}
          onOpen={(id) => setReading(requests.find((row) => row.id === id) ?? null)}
          total={requests.length}
          noun={requests.length === 1 ? "request" : "requests"}
          pending={busy}
        />
      </RecordListLayout>

      <LeaveTypesDialog
        open={managingTypes}
        onOpenChange={setManagingTypes}
        types={types}
        canEdit={canEdit}
        onCreate={newType}
        onEdit={setEditingType}
      />

      <Dialog.Presence>
        {editingType !== undefined ? (
          <LeaveTypeDialog
            key="LeaveTypeDialog"
            initial={editingType}
            onSaved={(saved) => {
              setTypes(saved);
              setEditingType(undefined);
            }}
            onClose={() => setEditingType(undefined)}
          />
        ) : null}
      </Dialog.Presence>

      <ConfirmDialog
        open={taking !== null}
        title="Take this ask back?"
        body="The days go back on the balance, and the ask reads as taken back."
        confirmLabel="Take back"
        busy={busy}
        onCancel={() => setTaking(null)}
        onConfirm={() => takeBack()}
      />
    </>
  );
}
