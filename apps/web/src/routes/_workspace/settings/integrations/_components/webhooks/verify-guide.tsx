import { Callout, CommandBlock, Section, Text } from "@repo/ui";

import { CopyButton } from "@/routes/_components/dialogs/copy-button";

const SAMPLE = [
  'import { Webhook } from "standardwebhooks";',
  "",
  "// the raw body, exactly as it arrived, and the three webhook-* headers",
  "const event = new Webhook(process.env.SIGNING_SECRET).verify(rawBody, headers);",
  "// throws if the signature or the time is wrong; event.data holds the ids",
];

/**
 * How a receiver checks a message. The signature follows the Standard Webhooks specification, so
 * a receiver can use its library in most languages instead of writing the check by hand.
 */
export function VerifyGuide() {
  return (
    <Section.Root>
      <Section.Header
        title="Checking a message"
        description="Every message is signed with this webhook's secret. Check it before trusting what is in it."
      />
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
        <CommandBlock
          commands={SAMPLE}
          button={<CopyButton text={SAMPLE.join("\n")} label="Copy the example" />}
        />
        <Text color="secondary">
          The signature follows the Standard Webhooks specification: HMAC-SHA256 over the message
          id, the time and the raw body, in the webhook-id, webhook-timestamp and webhook-signature
          headers. Refuse a time more than five minutes old. The same event can arrive more than
          once, with the same id; do the work once for each id.
        </Text>
        <Callout
          variant="info"
          width="full"
          title="Messages carry ids, not records"
          description="Read the record with a key that may read it. That way a message that leaks tells no one anything."
        />
      </div>
    </Section.Root>
  );
}
