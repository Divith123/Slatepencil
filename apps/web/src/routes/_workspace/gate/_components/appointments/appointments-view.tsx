import { useCallback, useEffect, useRef, useState } from "react";

import {
  Button,
  Chip,
  DatePicker,
  DetailSection,
  Heading,
  IconTicket,
  SidePanel,
  Text,
} from "@repo/ui";

import type { AppointmentDto, IssuedPassDto } from "@/lib/domain/gate";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { RevealDialog } from "@/routes/_components/dialogs/reveal-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useDateOrder, useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { callOffVisit, fetchAppointments } from "../../_lib/gate-api";
import { AppointmentsTable, appointmentStatusLabel } from "./appointments-table";
import { PlanVisitPanel } from "./plan-visit-panel";

type Panel = { kind: "plan" } | { kind: "visit"; id: string } | null;

/** The visits planned for a day, a way to plan one, and the pass it gives, shown once. */
export function AppointmentsView({
  initial,
  canWrite,
}: {
  initial: { day: string; appointments: AppointmentDto[] };
  canWrite: boolean;
}) {
  const fail = useFailureToast();
  const formatDate = useFormatDate();
  const dateOrder = useDateOrder();
  const [today] = useState(initial.day);
  const [day, setDay] = useState(initial.day);
  const [appointments, setAppointments] = useState(initial.appointments);
  const [error, setError] = useState<string | null>(null);
  const [panel, setPanel] = useState<Panel>(null);
  const [issued, setIssued] = useState<IssuedPassDto | null>(null);
  const [asking, setAsking] = useState<AppointmentDto | null>(null);
  const [busy, runBusy] = useBusy();
  const turn = useRef(0);

  const load = useCallback(async (forDay: string) => {
    const mine = ++turn.current;
    try {
      const page = await fetchAppointments(forDay);
      if (mine === turn.current) {
        setAppointments(page.appointments);
        setError(null);
      }
    } catch (failure) {
      if (mine === turn.current) {
        setError(failure instanceof Error ? failure.message : "The visits could not be loaded.");
      }
    }
  }, []);

  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    void load(day);
  }, [day, load]);

  const open =
    panel?.kind === "visit" ? appointments.find((one) => one.id === panel.id) : undefined;
  const isToday = day === today;

  async function callOff(one: AppointmentDto) {
    await runBusy(async () => {
      try {
        await callOffVisit(one.id);
        setAsking(null);
        setPanel(null);
        await load(day);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <RecordListLayout
        actions={
          canWrite ? (
            <NewRecordButton label="Plan a visit" onClick={() => setPanel({ kind: "plan" })} />
          ) : undefined
        }
        empty={
          appointments.length === 0 && !error ? (
            <EmptyList
              title={isToday ? "No visits planned for today" : "No visits planned for that day"}
              description="Plan a visit to give the visitor a pass. They show it at the gate and are signed in with it."
              actions={[
                canWrite && { label: "Plan a visit", onClick: () => setPanel({ kind: "plan" }) },
              ]}
            />
          ) : undefined
        }
        viewBar={{
          "aria-label": "Planned visits view",
          start: (
            <ViewName
              name={isToday ? "Today" : formatDate(day)}
              count={appointments.length.toLocaleString("en-US")}
            />
          ),
          details: (
            <DatePicker
              size="sm"
              aria-label="Show the visits of"
              value={day}
              dateFormat={dateOrder}
              clear="none"
              onChange={(next) => next && setDay(next)}
            />
          ),
        }}
        panel={{
          open: panel !== null,
          label: panel?.kind === "plan" ? "Plan a visit" : "Planned visit",
          content:
            panel?.kind === "plan" ? (
              <PlanVisitPanel
                key="plan"
                day={today}
                onIssued={(made) => {
                  setIssued(made);
                  setPanel(null);
                  if (made.appointment.expectedOn === day) void load(day);
                  else setDay(made.appointment.expectedOn);
                }}
                onClose={() => setPanel(null)}
              />
            ) : panel?.kind === "visit" && open ? (
              <>
                <RecordPanelTopBar
                  chip={
                    <Chip variant="soft" startElement={<IconTicket size="var(--t-icon-size-md)" />}>
                      {open.visitorName}
                    </Chip>
                  }
                  onClose={() => setPanel(null)}
                />
                <SidePanel.Body>
                  <div className={"slatepencil-px_3 slatepencil-pt_3"}>
                    <Heading level={2} size="lg">
                      {open.visitorName}
                    </Heading>
                    <Text color="tertiary">{`${appointmentStatusLabel(open.status)} · pass ends ${open.passTail}`}</Text>
                  </div>
                  <DetailSection title="Details">
                    <div
                      className={
                        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
                      }
                    >
                      <Text>{open.purpose}</Text>
                      {open.hostName ? (
                        <Text color="secondary">{`Seeing ${open.hostName}`}</Text>
                      ) : null}
                      {open.organisation ? (
                        <Text color="secondary">{open.organisation}</Text>
                      ) : null}
                      {open.visitorPhone ? (
                        <Text color="secondary">{open.visitorPhone}</Text>
                      ) : null}
                    </div>
                  </DetailSection>
                  {canWrite && open.status === "expected" ? (
                    <DetailSection title="Call off">
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
                        }
                      >
                        <div>
                          <Button
                            size="sm"
                            variant="outline"
                            disabled={busy}
                            onClick={() => setAsking(open)}
                          >
                            Call off this visit
                          </Button>
                        </div>
                        <Text color="tertiary">Their pass stops working. It cannot be undone.</Text>
                      </div>
                    </DetailSection>
                  ) : null}
                  <DetailSection title="The pass">
                    <Text color="tertiary" className={"slatepencil-px_3"}>
                      The pass was shown once, when the visit was planned. If it is lost, call this
                      visit off and plan it again.
                    </Text>
                  </DetailSection>
                </SidePanel.Body>
              </>
            ) : null,
        }}
      >
        {error ? (
          <ListFallback error={error} noMatch="" />
        ) : (
          <AppointmentsTable
            appointments={appointments}
            openId={panel?.kind === "visit" ? panel.id : null}
            onOpen={(id) => setPanel({ kind: "visit", id })}
          />
        )}
      </RecordListLayout>

      <RevealDialog
        open={issued !== null}
        title={issued ? `Pass for ${issued.appointment.visitorName}` : "Pass"}
        what="pass"
        value={issued?.pass ?? ""}
        note="Give this to the visitor. They show it at the gate, once, on the day of the visit."
        onClose={() => setIssued(null)}
      />
      <ConfirmDialog
        open={asking !== null}
        title="Call off this visit?"
        body={asking ? `${asking.visitorName}'s pass will stop working.` : ""}
        confirmLabel="Call off"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => asking && void callOff(asking)}
      />
    </>
  );
}
