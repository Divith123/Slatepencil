import { forgetWorkspace } from "@/lib/workspace/current";

import { useState } from "react";
import { useRouter } from "@/lib/nav";

import { API_URL } from "@/lib/api/client";
import { Button, Callout, Card, Heading, Text } from "@repo/ui";
import { lower, type Terms } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

type SetupSource = "import" | "migration" | "scratch";

/**
 * Where each recorded path continues. A spreadsheet goes straight to the student import, and
 * setting up from scratch starts with the classes. Moving from other software has no screen yet,
 * so it lands on the dashboard; when it does, this map is the only thing that changes.
 */
const DESTINATIONS: Record<SetupSource, string> = {
  import: "/students?import=1",
  migration: "/dashboard",
  scratch: "/classes",
};

function choicesFor(
  terms: Terms,
): Array<{ source: SetupSource; title: string; detail: string; action: string }> {
  const place = lower(terms.institution.one);
  return [
    {
      source: "import",
      title: "I have my data in Excel / CSV",
      detail: `${terms.person.many}, staff, ${lower(terms.group.many)} or other records are already in spreadsheets.`,
      action: "Import my data",
    },
    {
      source: "migration",
      title: "I’m moving from another software",
      detail: `We’ll help you move your existing ${place} structure and records.`,
      action: "Start migration",
    },
    {
      source: "scratch",
      title: "I’m setting up from scratch",
      detail: `Add your ${lower(terms.group.many)}, ${lower(terms.person.many)} and staff in Slatepencil yourself.`,
      action: "Start fresh",
    },
  ];
}

export function SetupChoices({ name }: { name: string }) {
  const terms = useTerms();
  const choices = choicesFor(terms);
  const router = useRouter();
  const [busy, setBusy] = useState<SetupSource | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function choose(source: SetupSource) {
    setBusy(source);
    try {
      const response = await fetch(`${API_URL}/v1/onboarding/setup`, {
        method: "POST",
        credentials: "include",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ source }),
      });
      if (!response.ok) {
        const body = (await response.json().catch(() => null)) as { message?: string } | null;
        throw new Error(body?.message ?? "That choice could not be saved.");
      }
      forgetWorkspace();
      router.push(DESTINATIONS[source]);
      router.refresh();
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : "That choice could not be saved.");
      setBusy(null);
    }
  }

  return (
    <div
      className={
        "slatepencil-mx_auto slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_720px slatepencil-flex-d_column slatepencil-gap_8 slatepencil-px_6 slatepencil-py_10"
      }
    >
      <header className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
        <Heading level={1} size="lg">
          {name} is ready.
        </Heading>
        <Text color="secondary">{`Now let’s bring your current ${lower(terms.institution.one)} setup into Slatepencil.`}</Text>
      </header>

      {error ? (
        <Callout variant="error" title={error} width="full" onClose={() => setError(null)} />
      ) : null}

      <section
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
        aria-labelledby="setup-question"
      >
        <Heading id="setup-question" level={2}>
          How are you setting up Slatepencil?
        </Heading>

        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          {choices.map((choice) => (
            <Card.Root key={choice.source} width="full">
              <Card.Content>
                <div
                  className={
                    "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_3"
                  }
                >
                  <Heading level={3}>{choice.title}</Heading>
                  <Text color="secondary">{choice.detail}</Text>
                  <Button
                    loading={busy === choice.source}
                    disabled={busy !== null && busy !== choice.source}
                    onClick={() => void choose(choice.source)}
                    type="button"
                    variant="solid"
                    color="accent"
                  >
                    {choice.action}
                  </Button>
                </div>
              </Card.Content>
            </Card.Root>
          ))}
        </div>
      </section>

      <section
        id="not-sure"
        className={
          "slatepencil-d_flex slatepencil-scr-mt_10 slatepencil-flex-d_column slatepencil-gap_1"
        }
        aria-label="Not sure"
      >
        <Text weight="semi-bold">Not sure?</Text>
        <Text color="secondary">
          {`You can start with your academic structure first. Nothing will be sent to ${lower(terms.person.many)}, ${lower(terms.parent.many)} or staff until you choose to go live.`}
        </Text>
      </section>
    </div>
  );
}
