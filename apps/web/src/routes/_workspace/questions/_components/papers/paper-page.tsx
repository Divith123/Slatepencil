import { useState } from "react";

import type { PaperDrawDto } from "@/lib/domain/questions";
import {
  Button,
  IconBook,
  IconCalendar,
  IconFile,
  IconLayers,
  IconLink,
  IconNumber9,
  IconPrinter,
  IconUser,
  InlineBanner,
  Link,
  PropertyList,
  SettingsRow,
  Tag,
  Text,
} from "@repo/ui";

import { AsideTabsPage } from "@/routes/_components/layout/module/aside-tabs-page";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { usePageTitle } from "@/lib/shell/page-title";
import { useFormatDate } from "@/lib/time/date-format-context";
import { relativeTime } from "@/lib/time/dates";
import { DIFFICULTY_COLORS, DIFFICULTY_LABELS, choiceLetter, marksDiffer } from "../../_lib/format";
import { plural } from "@/lib/format/plural";
import { AsideHeading } from "@/routes/_components/records/layout/aside-heading";

/**
 * One drawn paper: what it was drawn from and for on the left, and on the right its questions as
 * the versions that were drawn, never as the bank reads now. Those who write papers may show the
 * answers; everyone else reads it as a learner would.
 */
export function PaperPage({ paper, canKnowKey }: { paper: PaperDrawDto; canKnowKey: boolean }) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const [answers, setAnswers] = useState(false);
  usePageTitle(paper.name);

  const aside = (
    <>
      <AsideHeading title={paper.name}>
        <Tag color="gray" weight="medium">
          {plural(paper.totalMarks, "mark")}
        </Tag>
        {paper.exam === null ? (
          <Tag color="gray">{`Not linked to ${lower(terms.exam.one)}`}</Tag>
        ) : null}
      </AsideHeading>
      <PropertyList.Root>
        <PropertyList.Property icon={<IconBook />} label={terms.subject.one}>
          {paper.subjectName}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconLayers />} label="Blueprint">
          <Link href={`/questions/blueprints/${paper.blueprintId}`}>{paper.blueprintName}</Link>
        </PropertyList.Property>
        <PropertyList.Property icon={<IconNumber9 />} label="Questions">
          {String(paper.questionCount)}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconFile />} label="Seed">
          {paper.seed}
        </PropertyList.Property>
        <PropertyList.Property icon={<IconUser />} label="Drawn">
          {`${relativeTime(paper.createdAt)} by ${paper.createdByName}`}
        </PropertyList.Property>
        {paper.exam ? (
          <PropertyList.Property icon={<IconLink />} label={`For ${lower(terms.exam.one)}`}>
            <Link href={`/exams/${paper.exam.examId}`}>
              {`${paper.exam.examName}, ${paper.exam.className}`}
            </Link>
          </PropertyList.Property>
        ) : null}
        {paper.exam?.examDate ? (
          <PropertyList.Property icon={<IconCalendar />} label="Sat on">
            {formatDate(paper.exam.examDate)}
          </PropertyList.Property>
        ) : null}
      </PropertyList.Root>
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"}
      >
        {marksDiffer(paper) && paper.exam ? (
          <InlineBanner placement="embedded" status="warning">
            {`This paper adds up to ${plural(paper.totalMarks, "mark")}, but the ${lower(terms.exam.one)} paper is out of ${paper.exam.maxMarks}.`}
          </InlineBanner>
        ) : null}
        <Button
          href={`/question-papers/${paper.id}`}
          startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
        >
          Print the paper
        </Button>
        {canKnowKey ? (
          <Button
            href={`/question-papers/${paper.id}?key=1`}
            startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
          >
            Print with answers
          </Button>
        ) : null}
      </div>
    </>
  );

  return (
    <AsideTabsPage
      label="Paper"
      aside={aside}
      tabs={[
        {
          id: "paper",
          label: "Paper",
          icon: IconFile,
          content: (
            <div
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
              }
            >
              {canKnowKey ? (
                <SettingsRow
                  description="Mark the right answer under each question. The printed paper has its own button."
                  checked={answers}
                  onCheckedChange={setAnswers}
                >
                  Show the answers
                </SettingsRow>
              ) : null}
              <ol
                className={
                  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_5 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
                }
              >
                {paper.questions.map((one) => (
                  <li
                    key={one.versionId}
                    className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
                  >
                    <div
                      className={
                        "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
                      }
                    >
                      <Text weight="medium">{`Question ${one.position + 1}`}</Text>
                      <Tag color={DIFFICULTY_COLORS[one.difficulty]} weight="medium">
                        {DIFFICULTY_LABELS[one.difficulty]}
                      </Tag>
                      <Tag color="gray" weight="medium">
                        {plural(one.marks, "mark")}
                      </Tag>
                      <Link href={`/questions/${one.questionId}`}>{`Version ${one.version}`}</Link>
                    </div>
                    <Text className={"slatepencil-white-space_pre-wrap"}>{one.stem}</Text>
                    <ol
                      className={
                        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
                      }
                    >
                      {one.options.map((option, index) => (
                        <li key={option.id} className={"slatepencil-d_flex slatepencil-gap_3"}>
                          <Text color="tertiary" weight="medium">
                            {choiceLetter(index)}
                          </Text>
                          <Text
                            weight={answers && option.correct ? "medium" : undefined}
                            color={answers && option.correct ? "success" : undefined}
                            className={"slatepencil-white-space_pre-wrap"}
                          >
                            {answers && option.correct
                              ? `${option.text} (right answer)`
                              : option.text}
                          </Text>
                        </li>
                      ))}
                    </ol>
                  </li>
                ))}
              </ol>
            </div>
          ),
        },
      ]}
    />
  );
}
