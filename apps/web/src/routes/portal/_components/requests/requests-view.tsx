import { useState } from "react";
import { isOpen, type PortalRequestDto } from "@/lib/domain/requests";
import { Button, IconPlus, PageContent, Section } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { PortalEmpty } from "../shell/portal-empty";
import { RequestCard } from "./request-card";
import { RequestForm } from "./request-form";

/** What the parent asked the school, open ones first, and a way to ask again. */
export function RequestsView({ initial }: { initial: PortalRequestDto[] }) {
  const [requests, setRequests] = useState(initial);
  const [asking, setAsking] = useState(false);
  const terms = useTerms();
  const place = lower(terms.institution.one);
  const waiting = requests.filter((one) => isOpen(one.status)).length;

  const changed = (next: PortalRequestDto) =>
    setRequests((current) => current.map((one) => (one.id === next.id ? next : one)));
  const ordered = requests.toSorted((a, b) => Number(isOpen(b.status)) - Number(isOpen(a.status)));

  return (
    <PageContent>
      <Section.Root>
        <Section.Header
          title="Requests"
          description={
            requests.length === 0
              ? undefined
              : waiting === 0
                ? `Nothing waiting on the ${place}.`
                : `${waiting} waiting on the ${place}.`
          }
          adornment={
            asking ? undefined : (
              <Button
                variant="solid"
                color="accent"
                startIcon={<IconPlus size="var(--t-icon-size-md)" />}
                onClick={() => setAsking(true)}
              >
                {`Ask the ${place}`}
              </Button>
            )
          }
        />
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          {asking ? (
            <RequestForm
              onAsked={(request) => {
                setRequests((current) => [request, ...current]);
                setAsking(false);
              }}
              onCancel={() => setAsking(false)}
            />
          ) : null}
          {requests.length === 0 && !asking ? (
            <PortalEmpty
              mascot="nurse"
              title={`You have not asked the ${place} anything`}
              description="Ask for leave, a certificate or a change to your child's details, and follow the answer here."
              actions={[{ label: `Ask the ${place}`, onClick: () => setAsking(true) }]}
            />
          ) : (
            ordered.map((request) => (
              <RequestCard key={request.id} request={request} onChanged={changed} />
            ))
          )}
        </div>
      </Section.Root>
    </PageContent>
  );
}
