import { useEffect, useRef, useState } from "react";

import { Callout, DatePicker, Heading, Table, Text } from "@repo/ui";

import {
  LEDGER_KIND_LABELS,
  TOPUP_METHOD_LABELS,
  type ReconciliationDto,
} from "@/lib/domain/canteen";

import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { useMoney } from "@/lib/format/currency-context";
import { useDateOrder, useFormatDate } from "@/lib/time/date-format-context";
import { fetchBooks } from "../_lib/canteen-api";
import { problemSentence } from "../_lib/words";

const COLUMNS = "minmax(160px, 1fr) 100px 140px";

/**
 * The day book. For a day it shows what came into the wallets and what went out, and the top-ups
 * by the way they were paid, so the cash taken can be counted against the till. Whatever the day,
 * it also checks the books against themselves and says plainly whether every wallet is explained
 * by its ledger.
 */
export function BooksView({ initial }: { initial: ReconciliationDto }) {
  const money = useMoney();
  const formatDate = useFormatDate();
  const dateOrder = useDateOrder();
  const [books, setBooks] = useState(initial);
  const [day, setDay] = useState<string | null>(initial.day || null);
  const [failed, setFailed] = useState(false);
  const first = useRef(true);

  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    if (!day) return;
    const controller = new AbortController();
    void (async () => {
      try {
        const next = await fetchBooks(day, controller.signal);
        setBooks(next);
        setFailed(false);
      } catch {
        if (!controller.signal.aborted) setFailed(true);
      }
    })();
    return () => controller.abort();
  }, [day]);

  const sum = (kinds: readonly string[]) =>
    books.movements
      .filter((one) => kinds.includes(one.kind))
      .reduce((total, one) => total + one.amount, 0);

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-ai_flex-end slatepencil-jc_space-between slatepencil-gap_3 slatepencil-px_3 slatepencil-pt_3"
        }
      >
        <div>
          <Heading level={1} size="lg">
            Day book
          </Heading>
          <Text color="tertiary">{books.day ? formatDate(books.day) : ""}</Text>
        </div>
        <DatePicker
          aria-label="Day to look at"
          value={day}
          dateFormat={dateOrder}
          clear="none"
          onChange={setDay}
        />
      </div>

      <StatStrip
        stats={[
          {
            label: "Held in wallets",
            value: money(books.held),
            hint: `${books.wallets} wallets, now`,
          },
          { label: "Added", value: money(sum(["topup"])), hint: "Paid in on the day" },
          {
            label: "Spent",
            value: money(-sum(["purchase", "plan"])),
            hint: "Orders and meal plans",
          },
          { label: "Given back", value: money(sum(["refund"])), hint: "Refunds" },
        ]}
      />

      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        {failed ? (
          <Text color="danger" role="alert">
            That day could not be loaded.
          </Text>
        ) : null}

        {books.problems.length === 0 ? (
          <Callout
            variant="success"
            width="full"
            title="The books agree"
            description="Every wallet holds exactly what its ledger adds up to, and every order, refund and meal plan has its matching line."
          />
        ) : (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
            <Callout
              variant="error"
              width="full"
              title={`${books.problems.length} ${books.problems.length === 1 ? "place where" : "places where"} the books disagree`}
              description="Money is held that the ledger cannot explain, or the other way round. Do not correct it by hand until the cause is known."
            />
            <ul className={"slatepencil-m_0 slatepencil-ps_4"}>
              {books.problems.map((problem) => (
                <li key={`${problem.kind}-${problem.subject}-${problem.recorded}`}>
                  <Text role="alert">{problemSentence(problem, money)}</Text>
                </li>
              ))}
            </ul>
          </div>
        )}

        <section aria-label="Movements of the day">
          <Heading level={3} size="sm">
            Movements of the day
          </Heading>
          {books.movements.length === 0 ? (
            <Text color="tertiary">No money moved on this day.</Text>
          ) : (
            <Table.Root>
              <Table.Body>
                <Table.Row columns={COLUMNS}>
                  <Table.Header>Kind</Table.Header>
                  <Table.Header align="right">Lines</Table.Header>
                  <Table.Header align="right">Amount</Table.Header>
                </Table.Row>
                {books.movements.map((one) => (
                  <Table.Row key={one.kind} columns={COLUMNS}>
                    <Table.Cell tone="primary">{LEDGER_KIND_LABELS[one.kind]}</Table.Cell>
                    <Table.Cell align="right">{one.count}</Table.Cell>
                    <Table.Cell align="right">{money(one.amount)}</Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
          )}
        </section>

        <section aria-label="Added, by the way it was paid">
          <Heading level={3} size="sm">
            Added, by the way it was paid
          </Heading>
          {books.topupsByMethod.length === 0 ? (
            <Text color="tertiary">Nothing was added on this day.</Text>
          ) : (
            <Table.Root>
              <Table.Body>
                <Table.Row columns={COLUMNS}>
                  <Table.Header>Paid by</Table.Header>
                  <Table.Header align="right">Top-ups</Table.Header>
                  <Table.Header align="right">Amount</Table.Header>
                </Table.Row>
                {books.topupsByMethod.map((one) => (
                  <Table.Row key={one.method} columns={COLUMNS}>
                    <Table.Cell tone="primary">{TOPUP_METHOD_LABELS[one.method]}</Table.Cell>
                    <Table.Cell align="right">{one.count}</Table.Cell>
                    <Table.Cell align="right">{money(one.amount)}</Table.Cell>
                  </Table.Row>
                ))}
              </Table.Body>
            </Table.Root>
          )}
          <Text color="tertiary">Count the cash in the till against the cash line.</Text>
        </section>
      </div>
    </div>
  );
}
