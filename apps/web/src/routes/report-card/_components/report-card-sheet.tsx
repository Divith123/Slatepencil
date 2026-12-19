import { Heading, Separator, Table, Text } from "@repo/ui";

import { Detail, Letterhead, PrintPage, Paper } from "@/routes/_components/layout/print-sheet";

import {
  attendanceLine,
  coverOf,
  outcomeLine,
  subjectsOf,
} from "../../_workspace/report-cards/_lib/format";
import type { ReportCard } from "../../_workspace/report-cards/_lib/types";
import { percentText } from "../../_workspace/exams/_lib/format";
import { useFormatDate } from "@/lib/time/date-format-context";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

const marksOf = (entry: ReportCard["exams"][number], subject: string) =>
  entry.subjects.find((item) => item.subject === subject);

/** Subjects down the side and the exams across, then how each exam added up. */
function MarksTable({ card }: { card: ReportCard }) {
  const terms = useTerms();
  const subjects = subjectsOf(card);
  const columns = `minmax(120px,1.4fr) repeat(${card.exams.length}, minmax(96px,1fr))`;

  return (
    <Table.Root>
      <Table.Row columns={columns} mobileColumns={columns}>
        <Table.Header>{terms.subject.one}</Table.Header>
        {card.exams.map((entry) => (
          <Table.Header key={entry.exam.id} align="right">
            {entry.exam.name}
          </Table.Header>
        ))}
      </Table.Row>
      <Table.Body>
        {subjects.map((subject) => (
          <Table.Row key={subject} columns={columns} mobileColumns={columns}>
            <Table.Cell tone="primary">{subject}</Table.Cell>
            {card.exams.map((entry) => {
              const found = marksOf(entry, subject);
              const failed =
                found !== undefined &&
                (found.absent || (found.marks !== null && found.marks < found.passMarks));
              return (
                <Table.Cell key={entry.exam.id} tone="primary" align="right">
                  {found === undefined ? (
                    "–"
                  ) : (
                    <Text render={<span />} color={failed ? "danger" : "primary"}>
                      {found.absent
                        ? "Absent"
                        : found.marks === null
                          ? "–"
                          : `${found.marks} / ${found.maxMarks}`}
                    </Text>
                  )}
                </Table.Cell>
              );
            })}
          </Table.Row>
        ))}
        <Table.Row columns={columns} mobileColumns={columns}>
          <Table.Cell tone="primary">
            <Text weight="medium">Total</Text>
          </Table.Cell>
          {card.exams.map((entry) => (
            <Table.Cell key={entry.exam.id} tone="primary" align="right">
              <Text weight="medium">
                {entry.passed === null ? "–" : `${entry.total} / ${entry.maxTotal}`}
              </Text>
            </Table.Cell>
          ))}
        </Table.Row>
        <Table.Row columns={columns} mobileColumns={columns}>
          <Table.Cell tone="primary">Percentage</Table.Cell>
          {card.exams.map((entry) => (
            <Table.Cell key={entry.exam.id} tone="primary" align="right">
              {entry.passed === null ? "–" : percentText(entry.percent)}
            </Table.Cell>
          ))}
        </Table.Row>
        {card.exams.some((entry) => entry.grade !== "" && entry.exam.gradeScale !== "percent") ? (
          <Table.Row columns={columns} mobileColumns={columns}>
            <Table.Cell tone="primary">Grade</Table.Cell>
            {card.exams.map((entry) => (
              <Table.Cell key={entry.exam.id} tone="primary" align="right">
                {entry.exam.gradeScale === "percent" ? "" : entry.grade || "–"}
              </Table.Cell>
            ))}
          </Table.Row>
        ) : null}
        <Table.Row columns={columns} mobileColumns={columns}>
          <Table.Cell tone="primary">Result</Table.Cell>
          {card.exams.map((entry) => (
            <Table.Cell key={entry.exam.id} tone="primary" align="right">
              <Text
                render={<span />}
                color={entry.passed === false ? "danger" : "primary"}
                weight="medium"
              >
                {entry.passed === null ? "Marks to come" : entry.passed ? "Passed" : "Not passed"}
              </Text>
            </Table.Cell>
          ))}
        </Table.Row>
        <Table.Row columns={columns} mobileColumns={columns}>
          <Table.Cell tone="primary">Place</Table.Cell>
          {card.exams.map((entry) => (
            <Table.Cell key={entry.exam.id} tone="primary" align="right">
              {entry.rank === null ? "–" : `${entry.rank} of ${entry.ranked}`}
            </Table.Cell>
          ))}
        </Table.Row>
      </Table.Body>
    </Table.Root>
  );
}

function Remark({ title, text }: { title: string; text: string }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_96px slatepencil-flex-d_column slatepencil-gap_1 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-p_3"
      }
    >
      <Text color="tertiary">{title}</Text>
      <Text color="primary">{text || " "}</Text>
    </div>
  );
}

function Card({ card }: { card: ReportCard }) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const { institution, student } = card;
  const head = terms.head.one;

  return (
    <Paper
      label={`${terms.reportCard.one} of ${student.name}`}
      extra={"slatepencil-gap_5 mdDown:slatepencil-ov-x_auto print:slatepencil-break-after_page"}
    >
      <Letterhead institution={institution}>
        <Heading level={2} size="md">
          {terms.reportCard.one}
        </Heading>
        <Text color="secondary">{coverOf(card)}</Text>
      </Letterhead>

      <Separator orientation="horizontal" />

      <dl
        className={
          "slatepencil-m_0 slatepencil-d_grid slatepencil-grid-tc_repeat(3,_minmax(0,_1fr)) slatepencil-gap_4 mdDown:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
        }
      >
        <Detail label={terms.person.one} value={student.name} />
        <Detail label={terms.idNumber} value={student.admissionNumber || "—"} />
        <Detail
          label={terms.group.one}
          value={[student.className, student.sectionName].filter(Boolean).join(" · ") || "—"}
        />
        <Detail
          label="Date of birth"
          value={student.dateOfBirth ? formatDate(student.dateOfBirth) : "—"}
        />
        <Detail label={terms.guardian.one} value={student.guardianName || "—"} />
        <Detail label="Attendance" value={attendanceLine(card.attendance)} />
      </dl>

      {card.exams.length === 0 ? (
        <Text color="secondary">
          No {lower(terms.exam.many)} have been published for {coverOf(card)} yet.
        </Text>
      ) : (
        <MarksTable card={card} />
      )}

      {card.overall ? (
        <Text color="primary" weight="medium">
          All {lower(terms.exam.many)} together: {card.overall.total} of {card.overall.maxTotal}{" "}
          marks, {percentText(card.overall.percent)}
        </Text>
      ) : null}
      {card.outcome ? (
        <Text color="primary" weight="medium">
          {outcomeLine(card.outcome)}
        </Text>
      ) : null}

      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) slatepencil-gap_4 mdDown:slatepencil-grid-tc_repeat(1,_minmax(0,_1fr))"
        }
      >
        <Remark title={`${terms.lead.one}'s remarks`} text={card.remarks.teacher} />
        <Remark title={`${head}'s remarks`} text={card.remarks.principal} />
      </div>

      <Separator orientation="horizontal" />

      <footer
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(3,_minmax(0,_1fr)) slatepencil-gap_4 slatepencil-pt_8"
        }
      >
        {[terms.lead.one, head, terms.parent.one].map((who) => (
          <Text
            key={who}
            color="tertiary"
            className={
              "slatepencil-border-top-style_solid slatepencil-bd-t-w_default slatepencil-bd-c_border.color.light slatepencil-pt_1"
            }
          >
            {who}
          </Text>
        ))}
      </footer>
    </Paper>
  );
}

/**
 * Report cards set out for paper, one to a page. The page is always drawn in the light theme,
 * whatever the person has chosen, because it is meant for a printer; the bar above is hidden when
 * printing.
 */
export function ReportCardSheets({
  cards,
  autoPrint,
  back,
}: {
  cards: ReportCard[];
  autoPrint: boolean;
  back: { href: string; label: string };
}) {
  const terms = useTerms();

  return (
    <PrintPage
      back={back}
      autoPrint={autoPrint}
      canPrint={cards.length > 0}
      printLabel={
        cards.length > 1 ? `Print ${cards.length} ${lower(terms.reportCard.many)}` : "Print"
      }
    >
      {cards.length === 0 ? (
        <Text color="secondary">There are no {lower(terms.reportCard.many)} to print.</Text>
      ) : (
        cards.map((card) => <Card key={card.student.id} card={card} />)
      )}
    </PrintPage>
  );
}
