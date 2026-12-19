import { useEffect, useState } from "react";

import { answerText, type FormSummaryDto } from "@/lib/domain/forms";
import { Button, IconDownload, Table, Tag, Text } from "@repo/ui";

import { plural } from "@/lib/format/plural";
import { useTerms } from "@/lib/institution/terms-context";
import { relativeTime } from "@/lib/time/dates";
import { csvPath, fetchSummary } from "../../_lib/forms-api";
import { useResponseList } from "../../_lib/use-response-list";
import { SummaryView } from "./summary-view";

const CONSENT = { given: "Agreed", declined: "Declined", withdrawn: "Taken back" } as const;

/** What was answered: the totals first, then each response, and the whole as a spreadsheet. */
export function ResponsesSheet({
  formId,
  anonymous,
  consent,
}: {
  formId: string;
  anonymous: boolean;
  consent: boolean;
}) {
  const list = useResponseList(formId);
  const terms = useTerms();
  const [summary, setSummary] = useState<FormSummaryDto | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    fetchSummary(formId, controller.signal)
      .then(setSummary)
      .catch(() => !controller.signal.aborted && setFailed(true));
    return () => controller.abort();
  }, [formId]);

  const { questions } = list;
  const columns = [
    ...(anonymous ? [] : ["minmax(160px, 1.2fr)"]),
    "130px",
    ...(consent ? ["110px"] : []),
    ...questions.map(() => "minmax(170px, 1fr)"),
  ].join(" ");

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_4 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
        }
      >
        <Text aria-live="polite">
          {list.loading && list.items.length === 0 ? "Loading." : plural(list.total, "response")}
        </Text>
        <Button
          href={csvPath(formId)}
          download
          variant="outline"
          startIcon={<IconDownload size="var(--t-icon-size-md)" />}
        >
          Download answers
        </Button>
      </div>
      {anonymous ? (
        <Text color="secondary">
          This form is anonymous. The answers carry no name, and the file leaves out who gave them.
        </Text>
      ) : null}
      {failed ? (
        <Text color="secondary" role="alert">
          The totals could not be loaded.
        </Text>
      ) : null}
      {summary ? <SummaryView summary={summary} /> : null}
      {list.error ? (
        <Text color="secondary" role="alert">
          {list.error}
        </Text>
      ) : null}

      {list.responses.length > 0 ? (
        <div className={"slatepencil-ov-x_auto"}>
          <Table.Root className={"slatepencil-min-w_max-content"}>
            <Table.Row columns={columns}>
              {anonymous ? null : <Table.Header>{terms.person.one}</Table.Header>}
              <Table.Header>Answered</Table.Header>
              {consent ? <Table.Header>Consent</Table.Header> : null}
              {questions.map((question) => (
                <Table.Header key={question.id}>{question.label}</Table.Header>
              ))}
            </Table.Row>
            <Table.Body>
              {list.responses.map((one) => (
                <Table.Row key={one.id} columns={columns}>
                  {anonymous ? null : (
                    <Table.Cell tone="primary">{one.person?.name ?? ""}</Table.Cell>
                  )}
                  <Table.Cell>{relativeTime(one.submittedAt)}</Table.Cell>
                  {consent ? (
                    <Table.Cell>
                      {one.consent ? (
                        <Tag color={one.consent === "given" ? "green" : "gray"} weight="medium">
                          {CONSENT[one.consent]}
                        </Tag>
                      ) : (
                        ""
                      )}
                    </Table.Cell>
                  ) : null}
                  {questions.map((question) => (
                    <Table.Cell key={question.id}>
                      {answerText(question, one.answers[question.id])}
                    </Table.Cell>
                  ))}
                </Table.Row>
              ))}
            </Table.Body>
          </Table.Root>
        </div>
      ) : list.loading ? null : (
        <Text color="secondary">Nobody has answered yet.</Text>
      )}
      {list.responses.length < list.total ? (
        <div>
          <Button variant="ghost" loading={list.loading} onClick={list.loadMore}>
            {`Show more (${list.responses.length} of ${list.total})`}
          </Button>
        </div>
      ) : null}
    </div>
  );
}
