import { useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Field,
  Heading,
  IconCalendar,
  IconMoon,
  IconUser,
  Input,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { canCancel, canDecide, type LeaveDecision, type LeaveDto } from "@/lib/domain/hostel";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { cancelLeave, decideLeave } from "../../_lib/hostel-api";
import { shortDay } from "../../_lib/places";
import { LeaveStatusTag } from "./leave-status-tag";

/**
 * One leave beside the list: who, when and why, and what can still be done with it. A leave that
 * is waiting is approved or turned down once; one that is waiting or approved can be called off.
 */
export function LeavePanel({
  leave,
  canEdit,
  onChanged,
  onClose,
}: {
  leave: LeaveDto;
  canEdit: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [note, setNote] = useState("");

  async function act(work: () => Promise<unknown>) {
    await runBusy(async () => {
      try {
        await work();
        onChanged();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const decide = (decision: LeaveDecision) =>
    act(() => decideLeave(leave.id, decision, note.trim() || undefined));

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconMoon size="var(--t-icon-size-md)" />}>
            {`Leave, ${leave.studentName}`}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3 slatepencil-pt_3"
          }
        >
          <Heading level={2} size="lg">
            {leave.studentName}
          </Heading>
          <div>
            <LeaveStatusTag status={leave.status} />
          </div>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconCalendar />} label="Leaves on">
            {shortDay(leave.leavesOn)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Back on">
            {shortDay(leave.returnsOn)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconMoon />} label="Nights away">
            {leave.nights}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUser />} label="Taken by">
            {leave.collectedBy || "Not said"}
          </PropertyList.Property>
        </PropertyList.Root>

        {leave.reason ? (
          <DetailSection title="Reason">
            <Text className={"slatepencil-px_3"}>{leave.reason}</Text>
          </DetailSection>
        ) : null}
        {leave.decisionNote ? (
          <DetailSection title="Note on the decision">
            <Text className={"slatepencil-px_3"}>{leave.decisionNote}</Text>
          </DetailSection>
        ) : null}

        {canEdit && canDecide(leave.status) ? (
          <DetailSection title="Decide">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <Field.Root>
                <Field.Label htmlFor="leave-note">Note (optional)</Field.Label>
                <Input id="leave-note" value={note} onValueChange={setNote} maxLength={300} />
              </Field.Root>
              <div className={"slatepencil-d_flex slatepencil-gap_2"}>
                <Button
                  size="sm"
                  variant="solid"
                  color="accent"
                  loading={busy}
                  onClick={() => void decide("approve")}
                >
                  Approve
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={busy}
                  onClick={() => void decide("reject")}
                >
                  Turn down
                </Button>
              </div>
            </div>
          </DetailSection>
        ) : null}

        {canEdit && canCancel(leave.status) ? (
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
                  onClick={() => void act(() => cancelLeave(leave.id))}
                >
                  Call off this leave
                </Button>
              </div>
              <Text color="tertiary">
                They will need to be accounted for on the nights it covered.
              </Text>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>
    </>
  );
}
