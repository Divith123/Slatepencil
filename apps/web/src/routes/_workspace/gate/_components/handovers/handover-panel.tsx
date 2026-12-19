import { useState } from "react";

import {
  Button,
  Callout,
  Chip,
  DetailSection,
  Field,
  Heading,
  IconClock,
  IconShield,
  IconUser,
  Input,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { GATE_LIMITS, type HoldResolution, type ReleaseDto } from "@/lib/domain/gate";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { decideHold, markBack } from "../../_lib/gate-api";
import { stampOf } from "@/lib/time/stamps";
import { ReleaseOutcomeTag } from "./release-outcome-tag";

/**
 * One handover beside the list. A hold shows why it was held and, for someone who may decide it,
 * the two ways to close it, each needing a written reason. A child who was handed over can be
 * marked back, which is what lets them be handed over again later the same day.
 */
export function HandoverPanel({
  release,
  canGate,
  canDecide,
  onChanged,
  onClose,
}: {
  release: ReleaseDto;
  canGate: boolean;
  canDecide: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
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

  const decide = (resolution: HoldResolution) =>
    act(() => decideHold(release.id, resolution, note.trim()));
  const waiting = release.outcome === "held";
  const out = release.outcome === "released" && release.returnedAt === null;

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconShield size="var(--t-icon-size-md)" />}>
            {release.studentName}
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
            {release.studentName}
          </Heading>
          <Text color="tertiary">{release.className}</Text>
          <div>
            <ReleaseOutcomeTag release={release} />
          </div>
        </div>

        {waiting ? (
          <div className={"slatepencil-px_3 slatepencil-pt_3"}>
            <Callout
              variant="warning"
              width="full"
              title="Held for a supervisor"
              description={release.message}
            />
          </div>
        ) : null}

        <PropertyList.Root>
          <PropertyList.Property icon={<IconUser />} label="Collected by">
            {release.releasedTo}
          </PropertyList.Property>
          {release.relation ? (
            <PropertyList.Property icon={<IconUser />} label="Relation">
              {release.relation}
            </PropertyList.Property>
          ) : null}
          <PropertyList.Property icon={<IconClock />} label="At the gate">
            {stampOf(release.at)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconUser />} label="Officer">
            {release.officerName || "Not recorded"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconShield />} label="Identity">
            {release.idChecked ? release.idNote || "Checked" : "Not checked"}
          </PropertyList.Property>
          {release.returnedAt ? (
            <PropertyList.Property icon={<IconClock />} label="Back">
              {stampOf(release.returnedAt)}
            </PropertyList.Property>
          ) : null}
        </PropertyList.Root>

        {release.resolvedAt ? (
          <DetailSection title="Decision">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
              }
            >
              <Text>{release.resolutionNote}</Text>
              <Text color="tertiary">{`${release.resolvedByName}, ${stampOf(release.resolvedAt)}`}</Text>
            </div>
          </DetailSection>
        ) : null}

        {waiting && canDecide ? (
          <DetailSection title="Decide">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <Field.Root>
                <Field.Label htmlFor="hold-note">Why (required)</Field.Label>
                <Input
                  id="hold-note"
                  value={note}
                  onValueChange={setNote}
                  maxLength={GATE_LIMITS.noteMax}
                />
              </Field.Root>
              <div className={"slatepencil-d_flex slatepencil-gap_2"}>
                <Button
                  size="sm"
                  variant="solid"
                  color="accent"
                  loading={busy}
                  disabled={note.trim() === ""}
                  onClick={() => void decide("released")}
                >
                  Hand them over
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={busy || note.trim() === ""}
                  onClick={() => void decide("refused")}
                >
                  Do not hand over
                </Button>
              </div>
              <Text color="tertiary">
                {`Someone who is barred can never be handed ${lower(terms.person.one)} here: lift the bar first, with a reason, under Who may collect.`}
              </Text>
            </div>
          </DetailSection>
        ) : null}
        {waiting && !canDecide ? (
          <DetailSection title="Decide">
            <Text color="tertiary" className={"slatepencil-px_3"}>
              {`A supervisor decides this. Keep ${lower(terms.person.one)} at ${lower(terms.institution.one)} until they have.`}
            </Text>
          </DetailSection>
        ) : null}

        {out && canGate ? (
          <DetailSection title="Back again">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <div>
                <Button
                  size="sm"
                  variant="outline"
                  loading={busy}
                  onClick={() => void act(() => markBack(release.id))}
                >
                  Mark them back
                </Button>
              </div>
              <Text color="tertiary">
                Once they are back, they can be handed over again later today.
              </Text>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>
    </>
  );
}
