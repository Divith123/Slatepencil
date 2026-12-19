import { useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconBed,
  PropertyList,
  IconBuildings,
  IconCalendar,
  IconDoor,
  IconTag,
  SidePanel,
  Text,
} from "@repo/ui";

import type { StayDto } from "@/lib/domain/hostel";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { checkOut, moveResident } from "../../_lib/hostel-api";
import { shortDay, type FreeBed } from "../../_lib/places";

/**
 * One resident beside the list: where they sleep and since when, then the two things that can
 * happen to a stay. A move ends this stay and begins the next in one step, keeping the history;
 * checking out ends the stay for good.
 */
export function StayPanel({
  stay,
  beds,
  canEdit,
  onChanged,
  onClose,
}: {
  stay: StayDto;
  beds: FreeBed[];
  canEdit: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [target, setTarget] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);

  async function move() {
    if (!target) return;
    await runBusy(async () => {
      try {
        await moveResident(stay.id, target);
        onChanged();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  async function leave() {
    await runBusy(async () => {
      try {
        await checkOut(stay.id);
        setAsking(false);
        onChanged();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconBed size="var(--t-icon-size-md)" />}>
            {stay.studentName}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {stay.studentName}
          </Heading>
          <Text color="tertiary">
            {[stay.admissionNumber, stay.className].filter(Boolean).join(" · ") || terms.person.one}
          </Text>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconBuildings />} label="Building">
            {stay.buildingName}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconDoor />} label="Room">
            {stay.roomLabel}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Bed">
            {stay.bedLabel}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Since">
            {shortDay(stay.startedOn)}
          </PropertyList.Property>
        </PropertyList.Root>

        {canEdit ? (
          <>
            <DetailSection title="Move to another bed">
              <div
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
                }
              >
                <OptionSelect
                  label="New bed"
                  value={target}
                  placeholder={beds.length === 0 ? "No other free beds" : "Choose a bed"}
                  options={beds.map((one) => ({ value: one.id, label: one.label }))}
                  disabled={beds.length === 0 || busy}
                  onChange={setTarget}
                />
                <div>
                  <Button
                    size="sm"
                    variant="solid"
                    color="accent"
                    loading={busy}
                    disabled={target === null}
                    onClick={() => void move()}
                  >
                    Move
                  </Button>
                </div>
                <Text color="tertiary">
                  {`Their stay in bed ${stay.bedLabel} ends today and the new one begins. The history is kept.`}
                </Text>
              </div>
            </DetailSection>

            <DetailSection title="Leaving the hostel">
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
                    onClick={() => setAsking(true)}
                  >
                    Check out
                  </Button>
                </div>
                <Text color="tertiary">
                  {`Ends the stay and frees the bed. Any leave still to come is called off.`}
                </Text>
              </div>
            </DetailSection>
          </>
        ) : null}
      </SidePanel.Body>
      <ConfirmDialog
        open={asking}
        title="Check out of the hostel?"
        body={`${stay.studentName} will leave bed ${stay.bedLabel} in room ${stay.roomLabel} today. The stay stays in their history, and the bed becomes free for another ${lower(terms.person.one)}.`}
        confirmLabel="Check out"
        busy={busy}
        onCancel={() => setAsking(false)}
        onConfirm={() => void leave()}
      />
    </>
  );
}
