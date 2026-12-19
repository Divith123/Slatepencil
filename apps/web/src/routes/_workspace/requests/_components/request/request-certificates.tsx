import { CERTIFICATE_STATUS_LABELS } from "@/lib/domain/certificates";
import { isOpen, type RequestDetailDto } from "@/lib/domain/requests";
import { Button, DetailSection, IconCertificate, Link, Text } from "@repo/ui";

/**
 * The certificates prepared for a request that asks for one, and the way to prepare it. Issuing
 * the certificate resolves the request, so nobody closes it by hand.
 */
export function RequestCertificates({
  request,
  canPrepare,
}: {
  request: RequestDetailDto;
  canPrepare: boolean;
}) {
  const { certificates } = request;
  const open = isOpen(request.status);

  return (
    <DetailSection title="Certificates" count={certificates.length}>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_2"
        }
      >
        {certificates.map((one) => (
          <Link key={one.id} href={`/certificates?open=${one.id}`}>
            {`${one.number ?? "Draft"}, ${CERTIFICATE_STATUS_LABELS[one.status].toLowerCase()}`}
          </Link>
        ))}
        {open && canPrepare ? (
          <Button
            href={`/certificates?request=${request.id}`}
            startIcon={<IconCertificate size="var(--t-icon-size-md)" />}
          >
            Prepare certificate
          </Button>
        ) : null}
        {open ? <Text color="tertiary">It is resolved when the certificate is issued.</Text> : null}
      </div>
    </DetailSection>
  );
}
