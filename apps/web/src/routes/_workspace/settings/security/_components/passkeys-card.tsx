import { Button, Section, Text } from "@repo/ui";

import { useFormatDate } from "@/lib/time/date-format-context";
import { type PasskeyRow } from "./security-shared";

/** The passkeys on the account: Touch ID, Windows Hello, or a phone instead of a password. */
export function PasskeysCard({
  passkeys,
  busy,
  addPasskey,
  removePasskey,
}: {
  passkeys: PasskeyRow[];
  busy: boolean;
  addPasskey: () => void;
  removePasskey: (id: string) => void;
}) {
  const formatDate = useFormatDate();
  return (
    <Section.Root>
      <Section.Header
        title="Passkeys"
        description="A passkey signs you in with Touch ID, Windows Hello, or your phone instead of a password."
      />
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
        {passkeys.length > 0 ? (
          <ul className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
            {passkeys.map((passkey) => (
              <li
                key={passkey.id}
                className={
                  "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_3"
                }
              >
                <div
                  className={
                    "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
                  }
                >
                  <Text weight="semi-bold" color="primary">
                    {passkey.name || "Passkey"}
                  </Text>
                  <Text color="secondary">{`Added ${formatDate(passkey.createdAt)}`}</Text>
                </div>
                <Button color="danger" onClick={() => removePasskey(passkey.id)} type="button">
                  Remove
                </Button>
              </li>
            ))}
          </ul>
        ) : (
          <Text color="secondary">No passkeys on this account yet.</Text>
        )}

        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
          <Button loading={busy} onClick={addPasskey} type="button" variant="solid" color="accent">
            Create a passkey
          </Button>
        </div>
      </div>
    </Section.Root>
  );
}
