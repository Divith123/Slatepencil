import type { CertificateDetailDto } from "@/lib/domain/certificates";
import { Button, DetailSection, Link, Text } from "@repo/ui";

/**
 * What follows a certificate once it is issued: how anyone checks it, and the certificate it
 * replaced or that replaced it, each opened in the panel.
 */
export function CertificateTrail({
  certificate,
  onShow,
}: {
  certificate: CertificateDetailDto;
  onShow: (id: string) => void;
}) {
  return (
    <>
      {certificate.verification ? (
        <DetailSection title="Checking it">
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3 slatepencil-pb_2"
            }
          >
            <Text color="secondary">
              Anyone handed the paper can check it with the code printed on it.
            </Text>
            <Text weight="medium">{`Code ${certificate.verification.code}`}</Text>
            <Text color="tertiary">{`Fingerprint ${certificate.verification.fingerprint}`}</Text>
            <Link href={certificate.verification.url}>Open the check page</Link>
          </div>
        </DetailSection>
      ) : null}
      {certificate.replaces || certificate.replacedBy ? (
        <DetailSection title="History">
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_1 slatepencil-px_3 slatepencil-pb_2"
            }
          >
            {certificate.replaces ? (
              <Button variant="ghost" onClick={() => onShow(certificate.replaces?.id ?? "")}>
                {`Replaces ${certificate.replaces.number ?? "a certificate"}`}
              </Button>
            ) : null}
            {certificate.replacedBy ? (
              <Button variant="ghost" onClick={() => onShow(certificate.replacedBy?.id ?? "")}>
                {certificate.replacedBy.status === "draft"
                  ? "A replacement is being prepared"
                  : `Replaced by ${certificate.replacedBy.number ?? "another"}`}
              </Button>
            ) : null}
          </div>
        </DetailSection>
      ) : null}
    </>
  );
}
