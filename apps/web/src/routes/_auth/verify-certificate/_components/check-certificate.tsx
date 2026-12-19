import { useEffect, useState } from "react";
import { useRouter } from "@/lib/nav";
import { checkPath, longDate, readCode, type CertificateCheckDto } from "@/lib/domain/certificates";
import {
  Button,
  Card,
  Field,
  IconAlertTriangle,
  IconCheck,
  IconX,
  Input,
  Skeleton,
  Text,
} from "@repo/ui";

import { Detail } from "@/routes/_components/layout/print-sheet";
import { callApi, readFailure } from "@/lib/api/client";
import { AuthContent } from "../../_components/layout/auth-content";

type Outcome =
  | { kind: "checking" }
  | { kind: "found"; check: CertificateCheckDto }
  | { kind: "unknown"; message: string }
  | { kind: "failed"; message: string };

/** What the check says, in one line: whether the paper can be relied on. */
function verdictOf(check: CertificateCheckDto) {
  if (!check.intact) {
    return {
      icon: IconAlertTriangle,
      color: "danger" as const,
      title: "Do not rely on this certificate",
      text: "The record no longer matches what was issued. Ask the institution that issued it.",
    };
  }
  if (check.status === "revoked") {
    return {
      icon: IconX,
      color: "danger" as const,
      title: check.replacedBy ? `Replaced by ${check.replacedBy}` : "Revoked",
      text: check.replacedBy
        ? "The institution issued a new certificate in place of this one. Ask for that one."
        : "The institution withdrew this certificate. It is no longer valid.",
    };
  }
  return {
    icon: IconCheck,
    color: "success" as const,
    title: "Valid",
    text: "Issued by the institution below, and it still stands. Compare its details with the paper.",
  };
}

/**
 * The public check of a certificate. It asks from the browser, so a limit on how often one may
 * ask counts each visitor, and the code is read however it was typed.
 */
export function CheckCertificate({ code }: { code: string | null }) {
  const router = useRouter();
  const [typed, setTyped] = useState(code ?? "");
  const [outcome, setOutcome] = useState<Outcome | null>(code ? { kind: "checking" } : null);

  useEffect(() => {
    if (!code) return;
    const read = readCode(code);
    if (!read) {
      setOutcome({
        kind: "unknown",
        message: "That is not a certificate code. It has 16 letters and digits.",
      });
      return;
    }
    let current = true;
    setOutcome({ kind: "checking" });
    callApi(`/v1/certificate-checks/${read}`)
      .then(async (response) => {
        if (!current) return;
        if (response.ok) {
          const { check } = (await response.json()) as { check: CertificateCheckDto };
          if (current) setOutcome({ kind: "found", check });
          return;
        }
        const failure = await readFailure(response, "The certificate could not be checked.");
        if (current) {
          setOutcome({
            kind: response.status === 404 ? "unknown" : "failed",
            message: failure.message,
          });
        }
      })
      .catch(() => {
        if (current) {
          setOutcome({ kind: "failed", message: "The check could not be reached. Try again." });
        }
      });
    return () => {
      current = false;
    };
  }, [code]);

  const read = readCode(typed);

  return (
    <AuthContent
      title="Check a certificate"
      subtitle="Type the code printed under the QR code, or scan the code with a phone."
    >
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        <form
          className={"slatepencil-d_flex slatepencil-ai_flex-end slatepencil-gap_2"}
          onSubmit={(event) => {
            event.preventDefault();
            if (read) router.push(checkPath(read));
          }}
        >
          <Field.Root className={"slatepencil-flex_1"}>
            <Field.Label htmlFor="certificate-code">Code</Field.Label>
            <Input
              id="certificate-code"
              placeholder="XXXX-XXXX-XXXX-XXXX"
              value={typed}
              onValueChange={setTyped}
              maxLength={24}
              autoComplete="off"
              autoFocus={code === null}
            />
          </Field.Root>
          <Button type="submit" variant="solid" color="accent" disabled={!read}>
            Check
          </Button>
        </form>
        {outcome ? <Result outcome={outcome} /> : null}
      </div>
    </AuthContent>
  );
}

function Result({ outcome }: { outcome: Outcome }) {
  if (outcome.kind === "checking") {
    return (
      <output
        aria-busy="true"
        aria-label="Checking the certificate"
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
      >
        <Skeleton width="50%" height={20} />
        <Skeleton height={16} />
        <Skeleton height={16} />
      </output>
    );
  }
  if (outcome.kind !== "found") {
    return (
      <Text color={outcome.kind === "failed" ? "danger" : "secondary"} role="alert">
        {outcome.message}
      </Text>
    );
  }
  const { check } = outcome;
  const verdict = verdictOf(check);
  const Icon = verdict.icon;
  return (
    <Card.Root width="full">
      <Card.Content>
        <section
          aria-live="polite"
          aria-label="Result of the check"
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
        >
          <div className={"slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2"}>
            <Icon
              size="var(--t-icon-size-lg)"
              color={`var(--t-font-color-${verdict.color})`}
              aria-hidden
            />
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}>
              <Text weight="semi-bold" size="lg" color={verdict.color}>
                {verdict.title}
              </Text>
              <Text color="secondary">{verdict.text}</Text>
            </div>
          </div>
          <dl
            className={
              "slatepencil-m_0 slatepencil-d_grid slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) slatepencil-gap_3"
            }
          >
            <Detail label="Certificate" value={check.title} />
            <Detail label="Number" value={check.number} />
            <Detail label="Issued to" value={check.holder} />
            <Detail label="Issued by" value={check.institution} />
            <Detail label="Issued on" value={longDate(check.issuedOn)} />
            {check.revokedOn ? (
              <Detail label="Revoked on" value={longDate(check.revokedOn)} />
            ) : null}
            <Detail label="Fingerprint" value={check.fingerprint} />
          </dl>
        </section>
      </Card.Content>
    </Card.Root>
  );
}
