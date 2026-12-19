import type { FormSummaryDto, QuestionSummaryDto } from "@/lib/domain/forms";
import { Card, Heading, ProgressBar, Text } from "@repo/ui";

import { plural } from "@/lib/format/plural";

function Choices({ summary }: { summary: QuestionSummaryDto }) {
  const most = Math.max(1, ...summary.choices.map((one) => one.count));
  return (
    <ul
      aria-label={`Answers to ${summary.label}`}
      className={
        "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"
      }
    >
      {summary.choices.map((choice) => (
        <li
          key={choice.option}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}
        >
          <div className={"slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_2"}>
            <Text render={<span />}>{choice.option}</Text>
            <Text color="secondary" render={<span />}>
              {choice.count.toLocaleString("en-US")}
            </Text>
          </div>
          <ProgressBar
            value={(choice.count / most) * 100}
            minimumFill="none"
            shape="rounded"
            size="sm"
            ariaLabel={`${choice.option}: ${plural(choice.count, "answer")}`}
          />
        </li>
      ))}
    </ul>
  );
}

function One({ summary }: { summary: QuestionSummaryDto }) {
  return (
    <Card.Root width="full">
      <Card.Content>
        <article
          aria-label={summary.label || "Question"}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
        >
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}>
            <Heading level={3} size="md">
              {summary.label || "Question"}
            </Heading>
            <Text color="tertiary">{plural(summary.answered, "answer")}</Text>
          </div>
          {summary.choices.length > 0 ? <Choices summary={summary} /> : null}
          {summary.average !== null ? (
            <Text>{`Average ${summary.average.toLocaleString("en-US")}`}</Text>
          ) : null}
          {summary.samples.length > 0 ? (
            <ul
              aria-label={`Newest answers to ${summary.label}`}
              className={
                "slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"
              }
            >
              {summary.samples.map((sample, index) => (
                <li
                  key={index}
                  className={
                    "slatepencil-ps_3 slatepencil-border-inline-start-style_solid slatepencil-bd-s-w_selected slatepencil-bd-c_border.color.light slatepencil-white-space_pre-wrap slatepencil-ov-wrap_break-word"
                  }
                >
                  <Text>{sample}</Text>
                </li>
              ))}
            </ul>
          ) : null}
        </article>
      </Card.Content>
    </Card.Root>
  );
}

/** The answers added up, question by question. */
export function SummaryView({ summary }: { summary: FormSummaryDto }) {
  if (summary.questions.length === 0) return null;
  return (
    <section
      aria-label="Totals"
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
    >
      {summary.questions.map((one) => (
        <One key={one.id} summary={one} />
      ))}
    </section>
  );
}
