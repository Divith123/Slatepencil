import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconBriefcase,
  IconClock,
  IconIdCard,
  IconPhone,
  IconTag,
  IconUser,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import type { VisitDto } from "@/lib/domain/gate";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { signOut } from "../../_lib/gate-api";
import { clockOf, stampOf } from "@/lib/time/stamps";

/**
 * One visitor beside the list: who they are, whom they came to see, the badge, and signing them
 * out. A visit is never deleted, so the panel offers no removal: it is the record of who was
 * inside.
 */
export function VisitPanel({
  visit,
  canEdit,
  onChanged,
  onClose,
}: {
  visit: VisitDto;
  canEdit: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();

  async function leave() {
    await runBusy(async () => {
      try {
        await signOut(visit.id);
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
          <Chip variant="soft" startElement={<IconUser size="var(--t-icon-size-md)" />}>
            {visit.visitorName}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {visit.visitorName}
          </Heading>
          <Text color="tertiary">
            {visit.organisation || (visit.withPass ? "Came with a pass" : "Walked in")}
          </Text>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconBriefcase />} label="Seeing">
            {visit.hostName || "Not said"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconIdCard />} label="For">
            {visit.purpose || "Not said"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Badge">
            {visit.badgeNo || "None"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconIdCard />} label="Looked at">
            {visit.idSeen || "Not recorded"}
          </PropertyList.Property>
          {visit.visitorPhone ? (
            <PropertyList.Property icon={<IconPhone />} label="Phone">
              {visit.visitorPhone}
            </PropertyList.Property>
          ) : null}
          <PropertyList.Property icon={<IconClock />} label="In">
            {stampOf(visit.arrivedAt)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconClock />} label="Out">
            {visit.leftAt ? stampOf(visit.leftAt) : "Still inside"}
          </PropertyList.Property>
        </PropertyList.Root>

        {visit.notes ? (
          <DetailSection title="Notes">
            <Text className={"slatepencil-px_3"}>{visit.notes}</Text>
          </DetailSection>
        ) : null}

        {canEdit && !visit.leftAt ? (
          <DetailSection title="Leaving">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <div>
                <Button
                  size="sm"
                  variant="solid"
                  color="accent"
                  loading={busy}
                  onClick={() => void leave()}
                >
                  Sign out
                </Button>
              </div>
              <Text color="tertiary">
                {visit.badgeNo
                  ? `Take back badge ${visit.badgeNo}.`
                  : `They have been inside since ${clockOf(visit.arrivedAt)}.`}
              </Text>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>
    </>
  );
}
