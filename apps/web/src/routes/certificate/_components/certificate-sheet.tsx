import { QRCode } from "react-qr-code";
import { longDate, type CertificatePaperDto } from "@/lib/domain/certificates";
import { Heading, InlineBanner, Separator, Text } from "@repo/ui";

import { Letterhead, Paper, PrintPage } from "@/routes/_components/layout/print-sheet";
import { paragraphsOf } from "../../_workspace/certificates/_lib/presentation";

/**
 * A certificate set out for paper: the letterhead and the institution's heading picture, the
 * wording as it was issued, the signature, and the code and QR anyone can check it by. A draft or
 * a revoked certificate is shown, marked, but cannot be printed.
 */
export function CertificateSheet({ paper }: { paper: CertificatePaperDto }) {
  const { certificate, institution } = paper;
  const issued = certificate.status === "issued";
  const { verification, signatory } = certificate;
  const checkAt = verification ? new URL(verification.url) : null;

  return (
    <PrintPage
      back={{ href: `/certificates?open=${certificate.id}`, label: "Certificates" }}
      autoPrint={false}
      canPrint={issued}
    >
      <Paper
        label={`${certificate.title}, ${certificate.number ?? "draft"}`}
        extra={"slatepencil-gap_8 slatepencil-min-h_1123px print:slatepencil-min-h_auto"}
      >
        {certificate.status === "draft" ? (
          <InlineBanner status="warning" layout="compact">
            A draft, not yet issued. It is not valid until someone who signs for the institution
            issues it.
          </InlineBanner>
        ) : null}
        {certificate.status === "revoked" ? (
          <InlineBanner status="error" layout="compact">
            {`Revoked: ${certificate.revokeReason}. This certificate is no longer valid.`}
          </InlineBanner>
        ) : null}

        {institution.header ? (
          <img
            src={institution.header}
            alt=""
            className={
              "slatepencil-d_block slatepencil-w_100% slatepencil-max-h_160px slatepencil-obj-f_contain"
            }
          />
        ) : (
          <Letterhead institution={institution}>
            {certificate.number ? <Text color="secondary">{certificate.number}</Text> : null}
            {certificate.issuedOn ? (
              <Text color="secondary">{longDate(certificate.issuedOn)}</Text>
            ) : null}
          </Letterhead>
        )}

        <Separator orientation="horizontal" />

        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center"}>
          <Heading level={1} size="lg">
            {certificate.title}
          </Heading>
          {institution.header && certificate.number ? (
            <Text color="secondary">
              {[certificate.number, certificate.issuedOn ? longDate(certificate.issuedOn) : null]
                .filter(Boolean)
                .join(" · ")}
            </Text>
          ) : null}
        </div>

        <div
          className={
            "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_4"
          }
        >
          {paragraphsOf(certificate.body).map((paragraph, index) => (
            <Text
              key={index}
              size="lg"
              render={<p className={"slatepencil-m_0 slatepencil-white-space_pre-wrap"} />}
            >
              {paragraph}
            </Text>
          ))}
        </div>

        <footer
          className={
            "slatepencil-d_flex slatepencil-ai_flex-end slatepencil-jc_space-between slatepencil-gap_6 mdDown:slatepencil-flex-d_column-reverse mdDown:slatepencil-ai_flex-start"
          }
        >
          {verification && checkAt ? (
            <div className={"slatepencil-d_flex slatepencil-ai_flex-end slatepencil-gap_3"}>
              <QRCode value={verification.url} size={88} level="M" title="Check this certificate" />
              <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}>
                <Text color="secondary">{`Check it at ${checkAt.host}/verify-certificate`}</Text>
                <Text weight="medium">{`Code ${verification.code}`}</Text>
                <Text color="tertiary">{`Fingerprint ${verification.fingerprint}`}</Text>
              </div>
            </div>
          ) : (
            <span />
          )}
          <div
            className={
              "slatepencil-d_flex slatepencil-min-w_220px slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_0.5 slatepencil-mt_10 slatepencil-pt_2 slatepencil-border-top-style_solid slatepencil-bd-t-w_default slatepencil-bd-c_border.color.inverted"
            }
          >
            <Text weight="medium">{signatory.name || "Signature"}</Text>
            {signatory.title ? <Text color="secondary">{signatory.title}</Text> : null}
            <Text color="tertiary">{`for ${institution.name}`}</Text>
          </div>
        </footer>
      </Paper>
    </PrintPage>
  );
}
