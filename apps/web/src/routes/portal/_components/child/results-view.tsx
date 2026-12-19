import { Link } from "@/lib/nav";

import { Card, IconChevronRight, PageContent, Section, Tag, Text, VisuallyHidden } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useDateFormat } from "@/lib/time/date-format-context";
import { examDates, percentText } from "../../../_workspace/exams/_lib/format";
import { PortalEmpty } from "../shell/portal-empty";
import { placeOf, type ChildExamResult, type ParentResults } from "../../_lib/types";

/** What the parent is told first: passed, not passed, or that a mark is still to come. */
function Verdict({ result }: { result: ChildExamResult }) {
  if (result.passed === null) {
    return (
      <Tag color="gray" overflow="keep">
        Marks to come
      </Tag>
    );
  }
  return (
    <Tag color={result.passed ? "green" : "red"} weight="medium" overflow="keep">
      {result.passed ? "Passed" : "Not passed"}
    </Tag>
  );
}

/** One exam: the verdict, the total, grade and place, then each subject with its marks. */
function ExamCard({ result }: { result: ChildExamResult }) {
  const { exam } = result;
  const dates = examDates(exam.startDate, exam.endDate, useDateFormat());
  const summary = [
    result.passed === null ? null : `${result.total} of ${result.maxTotal} marks`,
    result.passed === null ? null : percentText(result.percent),
    exam.gradeScale === "percent" || result.grade === "" ? null : `Grade ${result.grade}`,
    result.rank === null ? null : `Place ${result.rank} of ${result.ranked}`,
  ].filter((item): item is string => item !== null);

  return (
    <Card.Root width="full">
      <Card.Content divider="line">
        <div
          className={
            "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_3"
          }
        >
          <div
            className={
              "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
            }
          >
            <Text weight="medium">{exam.name}</Text>
            {dates ? <Text color="tertiary">{dates}</Text> : null}
            {summary.length > 0 ? (
              <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-cg_3"}>
                {summary.map((item) => (
                  <Text key={item} color="secondary">
                    {item}
                  </Text>
                ))}
              </div>
            ) : null}
          </div>
          <div className={"slatepencil-flex-sh_0"}>
            <Verdict result={result} />
          </div>
        </div>
      </Card.Content>
      {result.subjects.map((subject, index) => {
        const failed =
          subject.absent || (subject.marks !== null && subject.marks < subject.passMarks);
        return (
          <Card.Content
            key={subject.subject}
            divider={index < result.subjects.length - 1 ? "line" : "none"}
          >
            <div
              className={
                "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3"
              }
            >
              <Text>{subject.subject}</Text>
              <Text color={failed ? "danger" : "primary"} weight="medium">
                {subject.absent
                  ? "Absent"
                  : subject.marks === null
                    ? "–"
                    : `${subject.marks} of ${subject.maxMarks}`}
                {failed && !subject.absent ? (
                  <VisuallyHidden> (below the pass mark)</VisuallyHidden>
                ) : null}
              </Text>
            </div>
          </Card.Content>
        );
      })}
    </Card.Root>
  );
}

/** The report cards the school has shared, each a link to the card set out to print. */
function SharedCards({ data }: { data: ParentResults }) {
  const terms = useTerms();
  if (data.reportCards.length === 0) return null;

  return (
    <Section.Root>
      <Section.Header
        title={terms.reportCard.many}
        description="Open one to read it, or to print it."
      />
      <Card.Root width="full">
        {data.reportCards.map((card, index) => {
          const name = card.termName ? `${card.termName} · ${card.yearName}` : card.yearName;
          const query = new URLSearchParams({
            year: card.yearId,
            ...(card.termId ? { term: card.termId } : {}),
          });
          return (
            <Link
              key={`${card.yearId}:${card.termId ?? ""}`}
              href={`/portal/report-card/${encodeURIComponent(data.child.id)}?${query.toString()}`}
              aria-label={`${terms.reportCard.one}, ${name}`}
              className={"slatepencil-d_block"}
            >
              <Card.Content
                interaction="highlight"
                divider={index < data.reportCards.length - 1 ? "line" : "none"}
              >
                <div
                  className={
                    "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3"
                  }
                >
                  <Text weight="medium">{name}</Text>
                  <IconChevronRight size="var(--t-icon-size-md)" aria-hidden />
                </div>
              </Card.Content>
            </Link>
          );
        })}
      </Card.Root>
    </Section.Root>
  );
}

/** A child's results in the exams whose results the institution has published. */
export function ResultsView({ data }: { data: ParentResults }) {
  const terms = useTerms();
  const { child, placed, results } = data;

  if (!placed && results.length === 0) {
    return (
      <PortalEmpty
        mascot="frog"
        title={`Not in a ${lower(terms.group.one)} yet`}
        description={`Results appear once the ${lower(terms.institution.one)} places your child in a ${lower(terms.group.one)}.`}
      />
    );
  }
  if (results.length === 0 && data.reportCards.length === 0) {
    return (
      <PortalEmpty
        mascot="scout"
        title="No results yet"
        description={`The ${lower(terms.institution.one)} publishes results here once the marks are in.`}
      />
    );
  }

  return (
    <PageContent>
      <SharedCards data={data} />
      {results.length > 0 ? (
        <Section.Root>
          <Section.Header title={terms.exam.many} description={placeOf(child, terms)} />
          {results.map((result) => (
            <ExamCard key={result.exam.id} result={result} />
          ))}
        </Section.Root>
      ) : null}
    </PageContent>
  );
}
