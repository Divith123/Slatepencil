import { useDateOrder, useDatePlaceholder, useFormatDate } from "@/lib/time/date-format-context";

import { useEffect, useState } from "react";

import {
  Dialog,
  DatePicker,
  Field,
  Input,
  IconCalendar,
  IconContacts,
  IconCash,
  IconTag,
  IconTask,
  SidePanel,
  Text,
  useToast,
} from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { DecisionFooter } from "../decision-footer";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { formatMoney, parseMoney } from "@/lib/domain/money";
import type { Reimbursement } from "@/lib/domain/payroll";
import { cancelClaim, createClaim, decideClaim, fetchStaffOptions } from "../../_lib/payroll-api";
import type { StaffOption } from "../../_lib/payroll-api";
import { FormDialog } from "../dialogs/form-dialog";
import { ClaimStatusTag } from "../status-tag";

import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";

/** The payroll office's claims page: the money owed back to the staff, decided and paid with a run. */
export function ClaimsView({
  initialClaims,
  currency,
  canEdit,
}: {
  canEdit: boolean;
  initialClaims: Reimbursement[];
  currency: string;
}) {
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const formatDate = useFormatDate();
  const [claims, setClaims] = useState(initialClaims);
  const [people, setPeople] = useState<StaffOption[]>([]);
  const [creating, setCreating] = useState(false);
  const [reading, setReading] = useState<Reimbursement | null>(null);
  const [taking, setTaking] = useState<Reimbursement | null>(null);
  const [busy, runBusy] = useBusy();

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

  function decide(claim: Reimbursement, decision: "approved" | "rejected") {
    void runBusy(async () => {
      try {
        const saved = await decideClaim(claim.id, decision, "");
        setClaims(saved.claims);
        setReading(saved.claims.find((row) => row.id === claim.id) ?? null);
        enqueueToast({
          variant: "success",
          children:
            decision === "approved"
              ? "Approved. A posted pay run settles it."
              : "The claim is declined.",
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
        await cancelClaim(taking.id);
        setClaims((rows) => rows.filter((one) => one.id !== taking.id));
        setTaking(null);
        setReading(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const columns: GridColumn<Reimbursement>[] = [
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
      id: "date",
      sortKey: "date",
      label: "Spent on",
      icon: <IconCalendar />,
      width: 140,
      render: (row) => formatDate(row.date),
    },
    {
      id: "label",
      sortKey: "label",
      label: "Description",
      icon: <IconTag />,
      width: 240,
      render: (row) => row.label,
    },
    {
      id: "amount",
      sortKey: "amount",
      label: "Amount",
      icon: <IconCash />,
      width: 160,
      render: (row) => formatMoney(row.amount, currency),
    },
    {
      id: "status",
      sortKey: "status",
      label: "Status",
      icon: <IconTask />,
      width: 150,
      render: (row) => <ClaimStatusTag status={row.status} />,
    },
  ];

  const sorted = useLocalSort(
    claims,
    {
      staff: (row) => row.staffName,
      date: (row) => row.date,
      label: (row) => row.label,
      amount: (row) => row.amount,
      status: (row) => row.status,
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
              label="New claim"
              onClick={() => setCreating(true)}
            />
          ) : undefined
        }
        empty={
          claims.length === 0 ? (
            <EmptyList
              mascot="raccoon"
              title="No claims yet"
              description="Record staff expenses here. Approved claims are paid through a pay run."
              actions={[
                canEdit &&
                  people.length > 0 && { label: "New claim", onClick: () => setCreating(true) },
              ]}
            />
          ) : undefined
        }
        viewBar={{
          "aria-label": "Claims view",
          start: <ViewName name="Claims" count={claims.length.toLocaleString("en-US")} />,
        }}
        panel={{
          open: reading !== null,
          label: "Claim",
          content: reading ? (
            <>
              <RecordPanelTopBar
                chip={<Text weight="medium">Claim</Text>}
                onClose={() => setReading(null)}
              />
              <SidePanel.Body>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"
                  }
                >
                  <ClaimStatusTag status={reading.status} />
                  <Text weight="medium">{reading.staffName}</Text>
                  <Text>{`${formatMoney(reading.amount, currency)} spent on ${formatDate(reading.date)}`}</Text>
                  <Text color="secondary">{reading.label}</Text>
                  <Text color="tertiary">{`Requested by ${reading.requestedByName || "the staff member"}.`}</Text>
                  {reading.decidedAt ? (
                    <Text color="tertiary">{`${reading.status === "paid" ? "Paid with a pay run" : reading.status} by ${reading.decidedByName}${reading.decisionNote ? `: ${reading.decisionNote}` : ""}.`}</Text>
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
          label="Claims"
          storageKey="payroll-claims"
          columns={columns}
          rows={sorted.rows}
          {...sorted.sorting}
          rowName={(row) => row.staffName}
          openId={reading?.id}
          onOpen={(id) => setReading(claims.find((row) => row.id === id) ?? null)}
          total={claims.length}
          noun={claims.length === 1 ? "claim" : "claims"}
          pending={busy}
        />
      </RecordListLayout>

      <Dialog.Presence>
        {creating ? (
          <ClaimDialog
            key="ClaimDialog"
            currency={currency}
            people={people}
            busy={busy}
            onSaved={(saved) => {
              setClaims(saved.claims);
              setCreating(false);
            }}
            onClose={() => setCreating(false)}
          />
        ) : null}
      </Dialog.Presence>

      <ConfirmDialog
        open={taking !== null}
        title="Take this claim back?"
        body="A claim still waiting can be taken back; nothing has been paid on it."
        confirmLabel="Take back"
        busy={busy}
        onCancel={() => setTaking(null)}
        onConfirm={() => takeBack()}
      />
    </>
  );
}

/** Files one claim: who spent it, on what day, and how much. */
function ClaimDialog({
  currency,
  people,
  busy,
  onSaved,
  onClose,
}: {
  currency: string;
  people: StaffOption[];
  busy: boolean;
  onSaved: (saved: { claims: Reimbursement[] }) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const [staffId, setStaffId] = useState<string | null>(null);
  const [date, setDate] = useState<string | null>(null);
  const [label, setLabel] = useState("");
  const [amount, setAmount] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [running, runInner] = useBusy();

  async function save() {
    const parsed = parseMoney(amount, currency);
    if (
      staffId === null ||
      date === null ||
      label.trim() === "" ||
      parsed === null ||
      parsed <= 0
    ) {
      setError(
        "Choose the person and the day, and give the claim a name and an amount above zero.",
      );
      return;
    }
    await runInner(async () => {
      setError(null);
      try {
        const saved = await createClaim({ staffId, date, label: label.trim(), amount: parsed });
        onSaved(saved);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That claim could not be filed.");
      }
    });
  }

  return (
    <FormDialog
      title="New claim"
      description="Money the institution owes a member of staff back. Approving it does not pay it; a pay run does."
      submitLabel="File the claim"
      open
      busy={busy || running}
      error={error}
      submitDisabled={staffId === null || date === null}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <Field.Root>
          <Field.Label htmlFor="payroll-claims-view-choice-1">Person</Field.Label>
          <OptionSelect
            id="payroll-claims-view-choice-1"
            label="Person"
            value={staffId}
            placeholder="Choose a person"
            options={people.map((one) => ({
              value: one.id,
              label: one.detail ? `${one.name} (${one.detail})` : one.name,
            }))}
            onChange={setStaffId}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="claim-date">Spent on</Field.Label>
          <DatePicker
            dateFormat={dateOrder}
            placeholder={datePlaceholder}
            id="claim-date"
            value={date}
            onChange={setDate}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="claim-label">What for</Field.Label>
          <Input
            id="claim-label"
            value={label}
            onValueChange={setLabel}
            maxLength={120}
            placeholder="Lab supplies"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="claim-amount">{`Amount (${currency})`}</Field.Label>
          <Input id="claim-amount" inputMode="decimal" value={amount} onValueChange={setAmount} />
        </Field.Root>
      </div>
    </FormDialog>
  );
}
