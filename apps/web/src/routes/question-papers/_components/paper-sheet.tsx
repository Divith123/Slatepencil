import type { PaperDrawDto } from "@/lib/domain/questions";
import { Heading, Separator, Text } from "@repo/ui";

import { Letterhead, Paper, PrintPage } from "@/routes/_components/layout/print-sheet";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { choiceLetter } from "../../_workspace/questions/_lib/format";
import { plural } from "@/lib/format/plural";

/**
 * A drawn paper set out for paper: the questions as they were drawn, each with its marks, and with
 * the right answers marked when the key is printed. The page is always drawn in the light theme
 * because it is meant for a printer.
 */
export function PaperSheet({
  paper,
  withKey,
  autoPrint,
}: {
  paper: PaperDrawDto;
  withKey: boolean;
  autoPrint: boolean;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();

  return (
    <PrintPage
      back={{ href: `/questions/papers/${paper.id}`, label: "Back" }}
      autoPrint={autoPrint}
      printLabel={withKey ? "Print with answers" : "Print"}
    >
      <Paper label={`${paper.name}${withKey ? ", with answers" : ""}`}>
        <Letterhead institution={paper.institution}>
          <Heading level={2} size="md">
            {withKey ? "Question paper with answers" : "Question paper"}
          </Heading>
          <Text color="secondary">{paper.name}</Text>
          <Text color="secondary">{`${terms.subject.one}: ${paper.subjectName}`}</Text>
          {paper.exam ? (
            <Text color="secondary">
              {`${paper.exam.examName}, ${paper.exam.className}${paper.exam.examDate ? `, ${formatDate(paper.exam.examDate)}` : ""}`}
            </Text>
          ) : null}
          <Text color="secondary" weight="medium">
            {`${plural(paper.totalMarks, "mark")} in all`}
          </Text>
        </Letterhead>

        <Separator orientation="horizontal" />

        <ol
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
          }
        >
          {paper.questions.map((one) => (
            <li
              key={one.versionId}
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-break-inside_avoid"
              }
            >
              <div className={"slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_4"}>
                <Text weight="medium" className={"slatepencil-white-space_pre-wrap"}>
                  {`${one.position + 1}. ${one.stem}`}
                </Text>
                <Text color="secondary" className={"slatepencil-flex-sh_0"}>
                  {`[${one.marks}]`}
                </Text>
              </div>
              <ol
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-m_0 slatepencil-ps_5 slatepencil-li-s_none"
                }
              >
                {one.options.map((option, index) => (
                  <li key={option.id} className={"slatepencil-d_flex slatepencil-gap_3"}>
                    <Text color="secondary">{`${choiceLetter(index)}.`}</Text>
                    <Text
                      weight={withKey && option.correct ? "medium" : undefined}
                      className={"slatepencil-white-space_pre-wrap"}
                    >
                      {withKey && option.correct ? `${option.text} (right answer)` : option.text}
                    </Text>
                  </li>
                ))}
              </ol>
            </li>
          ))}
        </ol>

        <Separator orientation="horizontal" />

        <Text color="tertiary">
          {`Set by ${paper.createdByName}. ${plural(paper.questionCount, "question")}.`}
        </Text>
      </Paper>
    </PrintPage>
  );
}
