import { useEffect, useState } from "react";

import {
  Button,
  Callout,
  Chip,
  DetailSection,
  Heading,
  IconCalendar,
  IconClock,
  IconIdCard,
  IconTag,
  IconUser,
  PropertyList,
  SidePanel,
  Text,
} from "@repo/ui";

import { describeWindow } from "@/lib/domain/calendar";
import {
  REVOKE_LABELS,
  type CredentialDto,
  type RevokeReason,
  type ZoneDto,
} from "@/lib/domain/cards";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { stampOf } from "@/lib/time/stamps";
import { useBusy } from "@/lib/ui/busy";
import {
  fetchZones,
  replaceCard,
  setAccess,
  withdrawCard,
  type AccessPayload,
} from "../../_lib/cards-api";
import { AccessDialog } from "./access-dialog";
import { ReasonDialog } from "./reason-dialog";
import { CardStateTag } from "./state-tag";

type Dialog = "access" | "replace" | "withdraw" | null;

/**
 * One card beside the list: whose it is, how long it is good, what it opens, and, for the front
 * office, printing it, changing what it opens, replacing it and withdrawing it. A card that has
 * been withdrawn is shown with who withdrew it and why, and offers nothing more: it cannot be
 * given anything, printed, or brought back.
 */
export function CardPanel({
  card,
  canEdit,
  onChanged,
  onClose,
}: {
  card: CredentialDto;
  canEdit: boolean;
  onChanged: (next: CredentialDto | null) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const [dialog, setDialog] = useState<Dialog>(null);
  const [zones, setZones] = useState<ZoneDto[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const live = card.state !== "revoked";

  useEffect(() => {
    if (dialog === "access") {
      fetchZones(false)
        .then(setZones)
        .catch(() => setError("The doors could not be loaded."));
    }
  }, [dialog]);

  function close() {
    setDialog(null);
    setError(null);
  }

  async function run(action: () => Promise<CredentialDto>, fallback: string) {
    await runBusy(async () => {
      setError(null);
      try {
        const next = await action();
        close();
        onChanged(next);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : fallback);
      }
    });
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconIdCard size="var(--t-icon-size-md)" />}>
            {card.label}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {card.holderName}
          </Heading>
          <Text color="tertiary">
            {[card.holderNumber, card.holderGroup].filter(Boolean).join(" · ")}
          </Text>
        </div>

        {card.state === "revoked" ? (
          <div className={"slatepencil-p_3"}>
            <Callout
              variant="error"
              width="full"
              title="This card has been withdrawn"
              description={`${REVOKE_LABELS[card.revokedReason ?? "other"]}${card.revokedNote ? `: ${card.revokedNote}` : ""}. It opens nothing, wherever it is scanned.`}
            />
          </div>
        ) : null}

        <PropertyList.Root>
          <PropertyList.Property icon={<IconUser />} label="Kind">
            {card.holderKind === "student" ? terms.person.one : "Staff"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Template">
            {card.templateName}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Good from">
            {formatDate(card.validFrom)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCalendar />} label="Good until">
            {formatDate(card.validUntil)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconIdCard />} label="Now">
            <CardStateTag state={card.state} />
          </PropertyList.Property>
          <PropertyList.Property icon={<IconClock />} label="Issued">
            {`${stampOf(card.issuedAt)}${card.issuedByName ? `, ${card.issuedByName}` : ""}`}
          </PropertyList.Property>
          {card.replacesLabel ? (
            <PropertyList.Property icon={<IconIdCard />} label="Replaces">
              {card.replacesLabel}
            </PropertyList.Property>
          ) : null}
          {card.revokedAt ? (
            <PropertyList.Property icon={<IconClock />} label="Withdrawn">
              {`${stampOf(card.revokedAt)}${card.revokedByName ? `, ${card.revokedByName}` : ""}`}
            </PropertyList.Property>
          ) : null}
        </PropertyList.Root>

        <DetailSection
          title={live ? "Opens" : "Opened before it was withdrawn"}
          count={card.access.length}
        >
          {card.access.length === 0 ? (
            <div className={"slatepencil-px_3"}>
              <Text color="tertiary">
                {live ? "No door. The card is turned away everywhere." : "No door."}
              </Text>
            </div>
          ) : (
            card.access.map((one) => {
              const limits = describeWindow(one, formatDate);
              return (
                <div key={one.zoneId} className={"slatepencil-px_3 slatepencil-py_1"}>
                  <Text>{one.zoneName}</Text>
                  <Text color="tertiary">{limits === "" ? "At all times" : limits}</Text>
                </div>
              );
            })
          )}
        </DetailSection>

        {canEdit && live ? (
          <DetailSection title="Actions">
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2 slatepencil-px_3"
              }
            >
              <Button size="sm" variant="solid" color="accent" href={`/cards-print?ids=${card.id}`}>
                Print
              </Button>
              <Button size="sm" onClick={() => setDialog("access")}>
                What it opens
              </Button>
              <Button size="sm" onClick={() => setDialog("replace")}>
                Replace
              </Button>
              <Button
                size="sm"
                color="danger"
                variant="outline"
                onClick={() => setDialog("withdraw")}
              >
                Withdraw
              </Button>
            </div>
            <div className={"slatepencil-px_3 slatepencil-pt_2"}>
              <Text color="tertiary">
                Replacing withdraws this card and makes its holder a new one at once.
              </Text>
            </div>
          </DetailSection>
        ) : null}
      </SidePanel.Body>

      <AccessDialog
        open={dialog === "access"}
        busy={busy}
        card={card}
        zones={zones}
        error={error}
        onSubmit={(next: AccessPayload[]) =>
          void run(() => setAccess(card.id, next), "The doors could not be saved.")
        }
        onClose={close}
      />
      <ReasonDialog
        open={dialog === "replace"}
        busy={busy}
        title={`Replace ${card.label}`}
        description={`${card.holderName} gets a new card at once, opening what this one did. This one stops opening anything.`}
        confirmLabel="Replace the card"
        error={error}
        onSubmit={(reason: RevokeReason, note: string) =>
          void run(
            () => replaceCard(card.id, { reason, note: note || undefined }),
            "The card could not be replaced.",
          )
        }
        onClose={close}
      />
      <ReasonDialog
        open={dialog === "withdraw"}
        busy={busy}
        title={`Withdraw ${card.label}`}
        description={`It stops opening anything from this moment, and cannot be brought back. ${card.holderName} will need a new card.`}
        confirmLabel="Withdraw the card"
        error={error}
        onSubmit={(reason: RevokeReason, note: string) =>
          void run(
            () => withdrawCard(card.id, { reason, note: note || undefined }),
            "The card could not be withdrawn.",
          )
        }
        onClose={close}
      />
    </>
  );
}
