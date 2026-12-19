import { useState } from "react";

import { Dialog, Button, Section, Table, Text, useToast } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney } from "@/lib/domain/money";
import type { MyPayrollDto } from "../../_lib/payroll-api";
import { takeClaimBack, takeLeaveBack } from "../../_lib/payroll-api";
import { PageActions } from "@/lib/shell/page-actions";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { PayslipCard } from "../payslip-card";
import { MONTH_NAMES } from "../../_lib/types";
import { LeaveAskDialog, MyClaimDialog } from "../dialogs/my-payroll-dialogs";
import { ClaimStatusTag, LeaveStatusTag } from "../status-tag";

/** What the signed-in member of staff sees of their own pay and leave, and nobody else's. */
export function MyView({ initial, today }: { initial: MyPayrollDto; today: string }) {
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const formatDate = useFormatDate();
  const [mine, setMine] = useState(initial);
  const [asking, setAsking] = useState(false);
  const [claiming, setClaiming] = useState(false);
  const [taking, setTaking] = useState<
    | { kind: "leave"; id: string; label: string }
    | { kind: "claim"; id: string; label: string }
    | null
  >(null);
  const [busy, runBusy] = useBusy();

  function takeBack() {
    if (!taking) return;
    void runBusy(async () => {
      try {
        const next =
          taking.kind === "leave" ? await takeLeaveBack(taking.id) : await takeClaimBack(taking.id);
        setMine(next);
        setTaking(null);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (mine.staff === null) {
    return (
      <div
        className={"slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto slatepencil-p_6"}
      >
        <EmptyList
          mascot="owl"
          title="You are not on the staff list yet"
          description="When the office adds you to the staff list, your leave and your payslips appear here."
        />
      </div>
    );
  }

  const pendingClaims = mine.claims.filter((one) => one.status === "pending");

  return (
    <div
      className={
        "slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto slatepencil-px_4 slatepencil-py_6 lg:slatepencil-px_8 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_8"
      }
    >
      <PageActions>
        <Button onClick={() => setClaiming(true)}>File a claim</Button>
        {mine.balances.length > 0 ? (
          <NewRecordButton label="Request leave" onClick={() => setAsking(true)} />
        ) : null}
      </PageActions>
      <Section.Root>
        <Section.Header
          title="Your leave"
          description={
            mine.balances.length > 0
              ? `What is left of each kind for ${mine.year}.`
              : `No kinds of leave on file for ${mine.year} yet.`
          }
        />
        {mine.balances.length > 0 ? (
          <div className={"slatepencil-ov-x_auto slatepencil-w_100%"}>
            <Table.Root className={"slatepencil-min-w_640px"}>
              <Table.Row columns="1fr 110px 110px 110px">
                <Table.Header>Kind</Table.Header>
                <Table.Header align="right">Granted</Table.Header>
                <Table.Header align="right">Taken</Table.Header>
                <Table.Header align="right">Left</Table.Header>
              </Table.Row>
              <Table.Body>
                {mine.balances.map((one) => (
                  <Table.Row key={one.typeId} columns="1fr 110px 110px 110px">
                    <Table.Cell tone="primary">{one.typeName}</Table.Cell>
                    <Table.Cell align="right" tone="tertiary">
                      {one.granted > 0 ? `${one.granted} days` : "—"}
                    </Table.Cell>
                    <Table.Cell align="right" tone="tertiary">
                      {`${one.taken} days`}
                    </Table.Cell>
                    <Table.Cell align="right">{`${one.left} days`}</Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
          </div>
        ) : null}
        {mine.requests.length > 0 ? (
          <div className={"slatepencil-mt_4"}>
            <div className={"slatepencil-ov-x_auto slatepencil-w_100%"}>
              <Table.Root className={"slatepencil-min-w_640px"}>
                <Table.Row columns="1fr 190px 70px 120px 110px">
                  <Table.Header>Kind</Table.Header>
                  <Table.Header>Dates</Table.Header>
                  <Table.Header align="right">Days</Table.Header>
                  <Table.Header>State</Table.Header>
                  <Table.Header />
                </Table.Row>
                <Table.Body>
                  {mine.requests.map((one) => (
                    <Table.Row key={one.id} columns="1fr 190px 70px 120px 110px">
                      <Table.Cell tone="primary" overflow="truncate">
                        {one.typeName}
                      </Table.Cell>
                      <Table.Cell tone="tertiary">
                        {`${formatDate(one.fromDate)} – ${formatDate(one.toDate)}`}
                      </Table.Cell>
                      <Table.Cell align="right">{String(one.days)}</Table.Cell>
                      <Table.Cell>
                        <LeaveStatusTag status={one.status} />
                      </Table.Cell>
                      <Table.Cell align="right">
                        {one.status === "pending" ? (
                          <Button
                            size="sm"
                            variant="ghost"
                            onClick={() =>
                              setTaking({
                                kind: "leave",
                                id: one.id,
                                label: `${one.typeName}, ${formatDate(one.fromDate)} to ${formatDate(one.toDate)}`,
                              })
                            }
                          >
                            Take back
                          </Button>
                        ) : null}
                      </Table.Cell>
                    </Table.Row>
                  ))}
                </Table.Body>
              </Table.Root>
            </div>
          </div>
        ) : null}
      </Section.Root>

      <Section.Root>
        <Section.Header
          title="Your payslips"
          description="The months that have been posted, most recent first."
        />
        {mine.payslips.length === 0 ? (
          <Text color="secondary">Your payslips appear here once the office posts a pay run.</Text>
        ) : (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            {mine.payslips.map((slip) => (
              <PayslipCard
                key={slip.id}
                slip={slip}
                title={`${MONTH_NAMES[slip.month] ?? slip.month} ${slip.year}`}
                currency={mine.currency}
              />
            ))}
          </div>
        )}
      </Section.Root>

      <Section.Root>
        <Section.Header
          title="Your claims"
          description={
            pendingClaims.length > 0
              ? `${pendingClaims.length} waiting. An approved one is settled by a pay run.`
              : "An approved claim is settled by a pay run."
          }
        />
        {mine.claims.length === 0 ? (
          <Text color="secondary">You have no expense claims yet.</Text>
        ) : (
          <div className={"slatepencil-ov-x_auto slatepencil-w_100%"}>
            <Table.Root className={"slatepencil-min-w_640px"}>
              <Table.Row columns="180px 2fr 140px 120px 110px">
                <Table.Header>Spent on</Table.Header>
                <Table.Header>What for</Table.Header>
                <Table.Header align="right">Amount</Table.Header>
                <Table.Header>State</Table.Header>
                <Table.Header />
              </Table.Row>
              <Table.Body>
                {mine.claims.map((one) => (
                  <Table.Row key={one.id} columns="180px 2fr 140px 120px 110px">
                    <Table.Cell tone="tertiary">{formatDate(one.date)}</Table.Cell>
                    <Table.Cell overflow="truncate">{one.label}</Table.Cell>
                    <Table.Cell align="right">{formatMoney(one.amount, mine.currency)}</Table.Cell>
                    <Table.Cell>
                      <ClaimStatusTag status={one.status} />
                    </Table.Cell>
                    <Table.Cell align="right">
                      {one.status === "pending" ? (
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={() =>
                            setTaking({
                              kind: "claim",
                              id: one.id,
                              label: `${one.label}, ${formatMoney(one.amount, mine.currency)}`,
                            })
                          }
                        >
                          Take back
                        </Button>
                      ) : null}
                    </Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
          </div>
        )}
      </Section.Root>

      <Dialog.Presence>
        {asking ? (
          <LeaveAskDialog
            key="LeaveAskDialog"
            types={mine.balances.map((one) => ({ id: one.typeId, name: one.typeName }))}
            today={today}
            busy={busy}
            onSaved={(next) => {
              setMine(next);
              setAsking(false);
              enqueueToast({ variant: "success", children: "The ask is in.", duration: 3000 });
            }}
            onClose={() => setAsking(false)}
          />
        ) : null}
      </Dialog.Presence>

      <Dialog.Presence>
        {claiming ? (
          <MyClaimDialog
            key="MyClaimDialog"
            currency={mine.currency}
            today={today}
            busy={busy}
            onSaved={(next) => {
              setMine(next);
              setClaiming(false);
              enqueueToast({ variant: "success", children: "The claim is filed.", duration: 3000 });
            }}
            onClose={() => setClaiming(false)}
          />
        ) : null}
      </Dialog.Presence>

      <ConfirmDialog
        open={taking !== null}
        title="Take this back?"
        body={taking ? `${taking.label} reads as taken back, and nothing has been paid on it.` : ""}
        confirmLabel="Take back"
        busy={busy}
        onCancel={() => setTaking(null)}
        onConfirm={() => takeBack()}
      />
    </div>
  );
}
