import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import {
  IconAlignLeft,
  IconChartBar,
  IconPencilRuler,
  IconPercent,
  IconSquareRoundedCheck,
  IconTag,
  IconTask,
  Tag,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { PersonName } from "@/routes/_components/records/record-table-parts";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchResults } from "../../_lib/exams-api";
import { percentText } from "../../_lib/format";
import type { ExamDetail, ResultRow } from "../../_lib/types";
import { useSheet } from "../../_lib/use-sheet";
import { paperColumn, sectionColumn } from "./mark-cell";
import { FilteredSheet, SheetPending } from "./sheet-bar";

const SORTS = {
  rank: (row: ResultRow) => row.rank,
  name: (row: ResultRow) => row.name,
  total: (row: ResultRow) => row.total,
  percent: (row: ResultRow) => row.percent,
};

const dash = (value: string | null) => value ?? "–";

/**
 * How each student did: their total, percentage, grade, pass or fail and place in the group. A
 * place is only given once every mark is in, so nobody is ranked on unfinished work. Results are
 * worked out from the marks each time, so they cannot disagree with them.
 */
export function ResultsSheetView({ exam }: { exam: ExamDetail }) {
  const terms = useTerms();
  const router = useRouter();
  const { sheet: results, error } = useSheet(
    fetchResults,
    exam.id,
    "The results could not be loaded.",
  );

  const rows = useMemo(() => results?.results ?? [], [results]);

  const columns = useMemo<GridColumn<ResultRow>[]>(() => {
    const papers = results?.papers ?? [];
    const names = new Map(papers.map((paper) => [paper.id, paper.subjectName]));
    return [
      {
        id: "name",
        label: terms.person.one,
        icon: <IconAlignLeft />,
        width: 200,
        primary: true,
        sortKey: "name",
        render: (row) => <PersonName id={row.id} name={row.name} />,
      },
      {
        id: "rank",
        label: "Place",
        icon: <IconTask />,
        width: 90,
        sortKey: "rank",
        render: (row) => (row.rank === null ? "" : row.rank),
      },
      {
        id: "total",
        label: "Total",
        icon: <IconChartBar />,
        width: 120,
        sortKey: "total",
        render: (row) => `${row.total} of ${row.maxTotal}`,
      },
      {
        id: "percent",
        label: "Percentage",
        icon: <IconPercent />,
        width: 120,
        sortKey: "percent",
        render: (row) => percentText(row.percent),
      },
      ...(exam.gradeScale === "percent"
        ? []
        : [
            {
              id: "grade",
              label: "Grade",
              icon: <IconTag />,
              width: 90,
              render: (row: ResultRow) => row.grade,
            } satisfies GridColumn<ResultRow>,
          ]),
      {
        id: "result",
        label: "Result",
        icon: <IconSquareRoundedCheck />,
        width: 130,
        render: (row) =>
          row.passed === null ? (
            <Tag color="gray">{row.missing} to enter</Tag>
          ) : (
            <Tag color={row.passed ? "green" : "red"} weight="medium">
              {row.passed ? "Passed" : "Not passed"}
            </Tag>
          ),
      },
      ...papers.map((paper) => paperColumn<ResultRow>(paper)),
      {
        id: "failed",
        label: "Not passed in",
        icon: <IconPencilRuler />,
        width: 220,
        tone: "secondary",
        render: (row) => row.failed.map((id) => names.get(id) ?? "").join(", "),
      },
      sectionColumn(terms.section.one),
    ];
  }, [exam.gradeScale, results?.papers, terms]);

  if (!results) return <SheetPending error={error} />;
  if (rows.length === 0 || results.papers.length === 0) {
    return (
      <ListMessage>
        Results appear here once there are {lower(terms.person.many)} in the group and{" "}
        {lower(terms.subject.many)} in the {lower(terms.exam.one)}.
      </ListMessage>
    );
  }

  const { summary } = results;
  const none = summary.complete === 0;
  return (
    <>
      <StatStrip
        stats={[
          {
            label: "Marking finished",
            value: `${summary.complete} of ${summary.students}`,
            hint: `${lower(terms.person.many)}`,
          },
          {
            label: "Passed",
            value: none ? "–" : percentText(summary.passRate ?? 0),
            hint: none ? undefined : `${summary.passed} of ${summary.complete}`,
          },
          {
            label: "Average",
            value: dash(summary.average === null ? null : percentText(summary.average)),
          },
          {
            label: "Highest",
            value: dash(summary.highest === null ? null : percentText(summary.highest)),
          },
        ]}
      />
      <FilteredSheet rows={rows}>
        {(shown) => (
          <ResultsGrid
            exam={exam}
            rows={shown}
            columns={columns}
            onOpen={(id) => router.push(`/students/${id}`)}
          />
        )}
      </FilteredSheet>
    </>
  );
}

/** The results table, sortable by place, name, total and percentage. */
function ResultsGrid({
  exam,
  rows,
  columns,
  onOpen,
}: {
  exam: ExamDetail;
  rows: ResultRow[];
  columns: GridColumn<ResultRow>[];
  onOpen: (studentId: string) => void;
}) {
  const terms = useTerms();
  const sorted = useLocalSort(rows, SORTS, "rank");

  return (
    <DataGrid
      label={`${exam.name} results`}
      storageKey={`exam-results-${exam.id}`}
      columns={columns}
      rows={sorted.rows}
      rowName={(row) => row.name}
      onOpen={onOpen}
      {...sorted.sorting}
      total={rows.length}
      noun={lower(rows.length === 1 ? terms.person.one : terms.person.many)}
    />
  );
}
