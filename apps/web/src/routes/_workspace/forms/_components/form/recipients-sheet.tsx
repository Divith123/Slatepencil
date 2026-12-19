import { useState } from "react";

import type { RecipientCountsDto, RecipientState } from "@/lib/domain/forms";
import { Button, IconRefresh, Input, Table, Tag, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { plural } from "@/lib/format/plural";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { relativeTime } from "@/lib/time/dates";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { RECIPIENT_STATE } from "../../_lib/format";
import { syncRecipients } from "../../_lib/forms-api";
import { useRecipientList } from "../../_lib/use-recipient-list";

const COLUMNS = "minmax(0, 1.4fr) minmax(0, 1fr) 150px minmax(0, 1.4fr)";

/** The line that says where everyone stands, in the words that matter for this form. */
function standing(counts: RecipientCountsDto, consent: boolean): string {
  const parts = [`Sent to ${counts.recipients.toLocaleString("en-US")}`];
  parts.push(
    consent
      ? `${counts.given} agreed, ${counts.declined} declined, ${counts.withdrawn} took it back, ${counts.renew} to ask again`
      : `${counts.answered} answered`,
  );
  parts.push(`${counts.waiting} waiting`);
  return parts.join(". ") + ".";
}

/** Who a form was sent to and where each of them stands, and a way to send it to people who joined since. */
export function RecipientsSheet({ formId, consent }: { formId: string; consent: boolean }) {
  const list = useRecipientList(formId);
  const terms = useTerms();
  const say = usePhrase();
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [note, setNote] = useState<string | null>(null);
  const { counts } = list;

  const states: { value: string; label: string }[] = [
    { value: "", label: "Everyone" },
    ...(Object.keys(RECIPIENT_STATE) as RecipientState[])
      .filter((one) => consent || !["given", "declined", "withdrawn", "renew"].includes(one))
      .filter((one) => !consent || one !== "answered")
      .map((one) => ({ value: one, label: RECIPIENT_STATE[one].label })),
  ];

  const send = () =>
    runBusy(async () => {
      try {
        const { added } = await syncRecipients(formId);
        setNote(
          added === 0
            ? "Nobody new to send it to."
            : `Sent to ${plural(added, lower(terms.person.one), lower(terms.person.many))} who joined since.`,
        );
        await list.reload();
      } catch (failure) {
        fail(failure);
      }
    });

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_3 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
      }
    >
      <Text aria-live="polite">
        {list.loading && list.items.length === 0 ? "Loading." : standing(counts, consent)}
      </Text>
      {counts.unreachable > 0 ? (
        <Text color="secondary">
          {say(
            `${plural(counts.unreachable, "{person} has", "{person.many} have")} no {guardian} email address, so nobody can answer for them in the portal.`,
          )}
        </Text>
      ) : null}
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <div className={"slatepencil-w_220px"}>
          <Input
            aria-label={`Search by ${lower(terms.person.one)} or ${lower(terms.idNumber)}`}
            placeholder="Search"
            value={list.searchText}
            onValueChange={list.setSearchText}
          />
        </div>
        <div className={"slatepencil-w_200px"}>
          <OptionSelect
            label="Show"
            value={list.filters.state}
            options={states}
            onChange={(next) => list.setFilter("state", next ?? "")}
          />
        </div>
        <Button
          variant="outline"
          loading={busy}
          startIcon={<IconRefresh size="var(--t-icon-size-md)" />}
          onClick={() => void send()}
        >
          {say("Send to {person.many} who joined since")}
        </Button>
      </div>
      {note ? (
        <Text color="secondary" render={<output />}>
          {note}
        </Text>
      ) : null}
      {list.error ? (
        <Text color="secondary" role="alert">
          {list.error}
        </Text>
      ) : null}
      <Table.Root>
        <Table.Row columns={COLUMNS}>
          <Table.Header>{terms.person.one}</Table.Header>
          <Table.Header>{terms.group.one}</Table.Header>
          <Table.Header>State</Table.Header>
          <Table.Header>Answered by</Table.Header>
        </Table.Row>
        <Table.Body>
          {list.recipients.map((one) => (
            <Table.Row key={one.id} columns={COLUMNS}>
              <Table.Cell tone="primary">
                <span className={"slatepencil-d_flex slatepencil-flex-d_column"}>
                  {one.person.name}
                  {one.reachable ? null : (
                    <Text color="tertiary" render={<span />}>
                      No email address to reach
                    </Text>
                  )}
                </span>
              </Table.Cell>
              <Table.Cell>{one.person.className ?? "None"}</Table.Cell>
              <Table.Cell>
                <Tag color={RECIPIENT_STATE[one.state].color} weight="medium">
                  {RECIPIENT_STATE[one.state].label}
                </Tag>
              </Table.Cell>
              <Table.Cell>
                {one.respondedAt
                  ? `${one.respondedByName ? `${one.respondedByName}, ` : ""}${relativeTime(one.respondedAt)}`
                  : ""}
              </Table.Cell>
            </Table.Row>
          ))}
        </Table.Body>
      </Table.Root>
      {list.recipients.length === 0 && !list.loading ? (
        <Text color="secondary">
          {list.query.q !== "" || list.filters.state !== ""
            ? "Nobody matches."
            : "It has not been sent to anyone."}
        </Text>
      ) : null}
      {list.recipients.length < list.total ? (
        <div>
          <Button variant="ghost" loading={list.loading} onClick={list.loadMore}>
            {`Show more (${list.recipients.length} of ${list.total})`}
          </Button>
        </div>
      ) : null}
    </div>
  );
}
