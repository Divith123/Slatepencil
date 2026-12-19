import { useCallback, useEffect, useState } from "react";
import { CERTIFICATE_FIELDS, type CertificateDetailDto } from "@/lib/domain/certificates";
import { requestLabel } from "@/lib/domain/requests";
import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconCalendar,
  IconCertificate,
  IconComment,
  IconFile,
  IconPenNib,
  IconPrinter,
  IconSchool,
  IconTag,
  IconTicket,
  IconUser,
  InlineBanner,
  Input,
  MainButton,
  PropertyList,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { RecordProperties, TextProperty } from "@/routes/_components/records/record-properties";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  changeDraft,
  discardDraft,
  fetchCertificate,
  issueCertificate,
  reissueCertificate,
  revokeCertificate,
} from "../_lib/certificates-api";
import { STATUS_COLORS, kindLabel, paragraphsOf, statusLabel } from "../_lib/presentation";
import { CertificateTrail } from "./certificate-trail";

type Asking = "issue" | "revoke" | "discard" | null;

/**
 * One certificate, opened from the register: what it says and about whom, where it stands, and
 * what can be done with it now. A draft is edited and issued; an issued one is printed, checked,
 * replaced or revoked. Every change comes back as the whole certificate.
 */
export function CertificatePanel({
  id,
  onChanged,
  onShow,
  onCreated,
  onDiscarded,
  onClose,
}: {
  id: string;
  onChanged: (certificate: CertificateDetailDto) => void;
  /** Opens another certificate in the panel: the one this replaces, or its replacement. */
  onShow: (id: string) => void;
  /** A certificate made from this one: its replacement. */
  onCreated: (certificate: CertificateDetailDto) => void;
  onDiscarded: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const say = usePhrase();
  const formatDate = useFormatDate();
  const fail = useFailureToast();
  const [certificate, setCertificate] = useState<CertificateDetailDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [asking, setAsking] = useState<Asking>(null);
  const [reason, setReason] = useState("");
  const [busy, runBusy] = useBusy();

  useEffect(() => {
    const controller = new AbortController();
    fetchCertificate(id, controller.signal)
      .then(setCertificate)
      .catch((failure: unknown) => {
        if (!controller.signal.aborted) {
          setError(
            failure instanceof Error ? failure.message : "This certificate could not be opened.",
          );
        }
      });
    return () => controller.abort();
  }, [id]);

  const apply = useCallback(
    (next: CertificateDetailDto) => {
      setCertificate(next);
      onChanged(next);
    },
    [onChanged],
  );

  if (!certificate) {
    return (
      <>
        <RecordPanelTopBar chip={<Chip variant="soft">Certificate</Chip>} onClose={onClose} />
        <SidePanel.Body>
          <PanelPlaceholder error={error} />
        </SidePanel.Body>
      </>
    );
  }

  const { can } = certificate;
  const draft = certificate.status === "draft";

  async function run(action: () => Promise<void>) {
    await runBusy(async () => {
      try {
        await action();
        setAsking(null);
        setReason("");
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const missing = certificate.missing.map((field) => lower(say(CERTIFICATE_FIELDS[field].label)));
  const holder = [certificate.student.name, certificate.student.className]
    .filter(Boolean)
    .join(", ");

  return (
    <>
      <RecordPanelTopBar
        chip={<Chip variant="soft">{certificate.number ?? "Draft"}</Chip>}
        open={
          certificate.student.id
            ? {
                href: `/students/${certificate.student.id}`,
                label: `Open the ${lower(terms.person.one)}'s record`,
              }
            : undefined
        }
        menu={
          can.discard
            ? {
                optionsLabel: "Certificate options",
                deleteLabel: "Discard draft",
                onDelete: () => setAsking("discard"),
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"
          }
        >
          <Heading level={2} size="lg">
            {certificate.title}
          </Heading>
          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1.5"}>
            <Tag color={STATUS_COLORS[certificate.status]} weight="medium">
              {statusLabel(certificate.status)}
            </Tag>
            {certificate.replaces ? (
              <Tag color="gray" weight="medium">
                Replacement
              </Tag>
            ) : null}
          </div>
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2 slatepencil-pt_1"
            }
          >
            {can.issue ? (
              <MainButton
                disabled={certificate.missing.length > 0}
                startIcon={<IconPenNib size="var(--t-icon-size-md)" />}
                onClick={() => setAsking("issue")}
              >
                Sign and issue
              </MainButton>
            ) : null}
            <Button
              href={`/certificate/${certificate.id}`}
              startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
            >
              {draft ? "Preview" : "Print"}
            </Button>
            {can.reissue ? (
              <Button
                variant="outline"
                loading={busy && asking === null}
                onClick={() => void run(async () => onCreated(await reissueCertificate(id)))}
              >
                Prepare a replacement
              </Button>
            ) : null}
            {can.revoke ? (
              <Button variant="ghost" color="danger" onClick={() => setAsking("revoke")}>
                Revoke
              </Button>
            ) : null}
          </div>
          {draft && missing.length > 0 ? (
            <InlineBanner status="warning" layout="compact" placement="embedded">
              {`It cannot be issued until the record has the ${missing.join(", ")}.`}
            </InlineBanner>
          ) : null}
          {draft && !can.issue && missing.length === 0 ? (
            <Text color="tertiary">
              Someone who signs for the institution issues it. Until then it can still change.
            </Text>
          ) : null}
          {certificate.status === "revoked" ? (
            <InlineBanner status="error" layout="compact" placement="embedded">
              {`Revoked${certificate.revokedAt ? ` on ${formatDate(certificate.revokedAt.slice(0, 10))}` : ""} by ${certificate.revokedByName}: ${certificate.revokeReason}`}
            </InlineBanner>
          ) : null}
        </div>
        <RecordProperties disabled={!can.edit} onError={fail}>
          <PropertyList.Property icon={<IconCertificate />} label="Number">
            {certificate.number ?? "Given when it is issued"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconTag />} label="Kind">
            {kindLabel(certificate.kind)}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconSchool />} label={terms.person.one}>
            {holder}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconFile />} label="Template">
            {certificate.template.version === null
              ? certificate.template.name
              : `${certificate.template.name}, version ${certificate.template.version}`}
          </PropertyList.Property>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Purpose"
            placeholder="None given"
            value={certificate.purpose}
            onSave={async (next) => apply(await changeDraft(id, { purpose: next }))}
          />
          <TextProperty
            icon={<IconComment />}
            label="Remarks"
            placeholder="None"
            value={certificate.remarks}
            onSave={async (next) => apply(await changeDraft(id, { remarks: next }))}
          />
          {certificate.request ? (
            <PropertyList.Property icon={<IconTicket />} label="Request">
              {requestLabel(certificate.request.number)}
            </PropertyList.Property>
          ) : null}
          <PropertyList.Property icon={<IconUser />} label="Prepared by">
            {certificate.preparedByName}
          </PropertyList.Property>
          {certificate.issuedOn ? (
            <PropertyList.Property icon={<IconCalendar />} label="Issued">
              {`${formatDate(certificate.issuedOn)} by ${certificate.issuedByName}`}
            </PropertyList.Property>
          ) : null}
          <PropertyList.Property
            icon={<IconPenNib />}
            label="Signed for"
            placeholder="Nobody named"
          >
            {[certificate.signatory.name, certificate.signatory.title].filter(Boolean).join(", ") ||
              null}
          </PropertyList.Property>
        </RecordProperties>
        <DetailSection title={draft ? "As it will read" : "Wording"}>
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_2"
            }
          >
            {paragraphsOf(certificate.body).map((paragraph, index) => (
              <Text
                key={index}
                render={<p className={"slatepencil-m_0 slatepencil-white-space_pre-wrap"} />}
              >
                {paragraph}
              </Text>
            ))}
          </div>
        </DetailSection>
        <CertificateTrail certificate={certificate} onShow={onShow} />
      </SidePanel.Body>
      <ConfirmDialog
        open={asking === "issue"}
        title={`Issue this ${kindLabel(certificate.kind).toLowerCase()}?`}
        body={
          certificate.replaces
            ? `It is numbered and signed in the institution's name, and ${certificate.replaces.number ?? "the one it replaces"} is revoked. Its wording cannot change after this.`
            : "It is numbered and signed in the institution's name. Its wording cannot change after this; it can only be revoked or replaced."
        }
        confirmLabel="Issue"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => void run(async () => apply(await issueCertificate(id)))}
      />
      <ConfirmDialog
        open={asking === "revoke"}
        title={`Revoke ${certificate.number ?? "this certificate"}?`}
        body={
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Text color="secondary">
              Anyone who checks its code is told it was revoked. The reason stays on the record.
            </Text>
            <Input
              aria-label="Why it is revoked"
              placeholder="Why, in a line"
              value={reason}
              onValueChange={setReason}
              maxLength={500}
              autoComplete="off"
            />
          </div>
        }
        confirmLabel="Revoke"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => {
          if (reason.trim() !== "")
            void run(async () => apply(await revokeCertificate(id, reason)));
        }}
      />
      <ConfirmDialog
        open={asking === "discard"}
        title="Discard this draft?"
        body="Nothing was issued, so nothing else changes."
        confirmLabel="Discard"
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() =>
          void run(async () => {
            await discardDraft(id);
            onDiscarded();
          })
        }
      />
    </>
  );
}
