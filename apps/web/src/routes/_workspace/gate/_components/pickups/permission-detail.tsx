import { useState } from "react";

import {
  Button,
  Callout,
  Chip,
  DetailSection,
  Field,
  Heading,
  IconCalendar,
  IconIdCard,
  IconKey,
  IconPhone,
  IconUser,
  Input,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { GATE_LIMITS, describeWindow, type PickupPermissionDto } from "@/lib/domain/gate";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { withdrawPermission } from "../../_lib/gate-api";
import { stampOf } from "@/lib/time/stamps";
import { PermissionTag } from "./permissions-table";

/**
 * One permission or bar beside the list. It cannot be edited, since the record of who was allowed
 * when must stay whole: to change one, withdraw it with a reason and make a new one. Lifting a bar
 * says what it does, because that is the action that lets someone collect a child again.
 */
export function PermissionDetail({
  permission,
  canEdit,
  onChanged,
  onClose,
}: {
  permission: PickupPermissionDto;
  canEdit: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const formatDate = useFormatDate();
  const [busy, runBusy] = useBusy();
  const [note, setNote] = useState("");

  const bar = permission.effect === "deny";
  const live = permission.revokedAt === null;
  const when = describeWindow(permission, (day) => formatDate(day));

  async function withdraw() {
    await runBusy(async () => {
      try {
        await withdrawPermission(permission.id, note.trim());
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
          <Chip variant="soft" startElement={<IconKey size="var(--t-icon-size-md)" />}>
            {permission.personName}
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
            {permission.personName}
          </Heading>
          <Text color="tertiary">
            {`${bar ? "Barred from collecting" : "May collect"} ${permission.studentName}`}
          </Text>
          <div>
            <PermissionTag permission={permission} />
          </div>
        </div>

        <PropertyList.Root>
          <PropertyList.Property icon={<IconUser />} label="Relation">
            {permission.relation || "Not said"}
          </PropertyList.Property>
          {permission.phone ? (
            <PropertyList.Property icon={<IconPhone />} label="Phone">
              {permission.phone}
            </PropertyList.Property>
          ) : null}
          {permission.idHint ? (
            <PropertyList.Property icon={<IconIdCard />} label="Check">
              {permission.idHint}
            </PropertyList.Property>
          ) : null}
          <PropertyList.Property icon={<IconCalendar />} label="When">
            {when || "Always"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Made">
            {stampOf(permission.createdAt)}
          </PropertyList.Property>
        </PropertyList.Root>

        {permission.note ? (
          <DetailSection title={bar ? "Why they are barred" : "Note"}>
            <Text className={"slatepencil-px_3"}>{permission.note}</Text>
          </DetailSection>
        ) : null}
        {permission.revokedAt ? (
          <DetailSection title={bar ? "Why the bar was lifted" : "Why it was withdrawn"}>
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
              }
            >
              <Text>{permission.revokedNote}</Text>
              <Text color="tertiary">{stampOf(permission.revokedAt)}</Text>
            </div>
          </DetailSection>
        ) : null}

        {canEdit && live ? (
          <DetailSection title={bar ? "Lift the bar" : "Withdraw"}>
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
              }
            >
              {bar ? (
                <Callout
                  variant="warning"
                  width="full"
                  title={`This lets them collect the ${lower(terms.person.one)} again`}
                  description="Only lift a bar that was made in error or no longer stands. The reason is kept."
                />
              ) : null}
              <Field.Root>
                <Field.Label htmlFor="withdraw-note">Why (required)</Field.Label>
                <Input
                  id="withdraw-note"
                  value={note}
                  onValueChange={setNote}
                  maxLength={GATE_LIMITS.noteMax}
                />
              </Field.Root>
              <div>
                <Button
                  size="sm"
                  variant={bar ? "solid" : "outline"}
                  color={bar ? "accent" : undefined}
                  loading={busy}
                  disabled={note.trim() === ""}
                  onClick={() => void withdraw()}
                >
                  {bar ? "Lift the bar" : "Withdraw"}
                </Button>
              </div>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>
    </>
  );
}
