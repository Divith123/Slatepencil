import { Callout, CommandBlock, Section, Text } from "@repo/ui";

import { CopyButton } from "@/routes/_components/dialogs/copy-button";

/**
 * How a system uses a key, with the address of this deployment filled in. The roster follows
 * OneRoster 1.2 Rostering, so a system that already speaks it needs only the address and the key.
 */
export function UsageGuide({ apiBase }: { apiBase: string }) {
  const read = `curl -H "Authorization: Bearer YOUR_KEY" "${apiBase}/users?limit=100"`;
  const changed = `curl -H "Authorization: Bearer YOUR_KEY" "${apiBase}/users?filter=dateLastModified%3E'2026-01-01T00:00:00Z'"`;
  return (
    <Section.Root>
      <Section.Header
        title="Using a key"
        description="Send it as a bearer key. Every answer is limited to your own institution and to what the key may read."
      />
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
        <Text weight="medium">The address</Text>
        <CommandBlock
          commands={[apiBase]}
          button={<CopyButton text={apiBase} label="Copy the address" />}
        />
        <Text weight="medium">Read the people a key may see</Text>
        <CommandBlock
          commands={[read]}
          button={<CopyButton text={read} label="Copy the example" />}
        />
        <Text weight="medium">Read only what changed since a time</Text>
        <CommandBlock
          commands={[changed]}
          button={<CopyButton text={changed} label="Copy the example" />}
        />
        <Text color="secondary">
          The resources are orgs, academicSessions, classes, users and enrollments. A page holds up
          to 1000 records; follow the Link header for the next one. Records that are no longer in
          use come back with the status tobedeleted rather than disappearing. Filter by
          dateLastModified and status.
        </Text>
        <Callout
          variant="info"
          width="full"
          title="Modelled on OneRoster 1.2 Rostering"
          description="It carries the people, classes and enrolments a system needs to set itself up, not courses or grades."
        />
      </div>
    </Section.Root>
  );
}
