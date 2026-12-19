import { useMemo, useState } from "react";

import {
  Button,
  IconAlignLeft,
  IconComment,
  IconFilter,
  IconPencilRuler,
  IconPrinter,
  IconSchool,
  IconTask,
  ViewBar,
  ViewBarPicker,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback, ListMessage } from "@/routes/_components/lists/states/list-message";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { PersonName } from "@/routes/_components/records/record-table-parts";
import { ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lower } from "@/lib/institution/terms";
import { PageActions } from "@/lib/shell/page-actions";
import { useTerms } from "@/lib/institution/terms-context";
import { percentText } from "../../exams/_lib/format";
import { useFormatDate } from "@/lib/time/date-format-context";
import { printHref, saveRemarks, setShared } from "../_lib/report-cards-api";
import type { ExamYear, ReportCardsOverview, Scope } from "../_lib/types";
import { useOverview } from "../_lib/use-overview";
import { useBusy } from "@/lib/ui/busy";
import type { SchoolClass } from "@/lib/directory/classes";

type Row = ReportCardsOverview["students"][number];

/**
 * A group's report cards: how each student did across the exams, the remarks to write on each,
 * and whether the families can see them yet. Opening a student prints their card; the button above
 * prints the whole group's.
 */
export function ReportCardsView({
  classes,
  years,
  initial,
  canEdit,
}: {
  classes: SchoolClass[];
  years: { years: ExamYear[]; currentId: string | null };
  initial: { classId: string; scope: Scope; overview: ReportCardsOverview | null };
  canEdit: boolean;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const fail = useFailureToast();
  const [classId, setClassId] = useState(initial.classId);
  const [scope, setScope] = useState<Scope>(initial.scope);
  const { overview, error, loading, set } = useOverview(initial, classId, scope);
  const [asking, setAsking] = useState(false);
  const [busy, runBusy] = useBusy();
  const many = lower(terms.reportCard.many);
  const person = lower(terms.person.many);
  const year = years.years.find((item) => item.id === scope.yearId);
  const editable = canEdit && overview !== null && !overview.year.locked;
  const published = overview?.exams.filter((exam) => exam.status === "published").length ?? 0;

  const columns = useMemo<GridColumn<Row>[]>(() => {
    const remark = (id: "teacher" | "principal", label: string): GridColumn<Row> => {
      const field = id === "teacher" ? "teacherRemark" : "principalRemark";
      return {
        id,
        label,
        icon: <IconComment />,
        width: 260,
        render: (row) => row[field],
        editor: editable
          ? {
              kind: "text",
              label,
              clearable: true,
              value: (row) => row[field],
              save: async (row, next) => {
                await saveRemarks(row.id, scope, { [id]: next });
                if (overview) {
                  set({
                    ...overview,
                    students: overview.students.map((item) =>
                      item.id === row.id ? { ...item, [field]: next } : item,
                    ),
                  });
                }
              },
            }
          : undefined,
      };
    };
    // What a teacher needs first is the name, the result and the remarks; the rest follows.
    return [
      {
        id: "name",
        label: terms.person.one,
        icon: <IconAlignLeft />,
        width: 170,
        primary: true,
        render: (row) => <PersonName id={row.id} name={row.name} />,
      },
      {
        id: "overall",
        label: "Overall",
        icon: <IconTask />,
        width: 90,
        render: (row) => (row.percent === null ? "" : percentText(row.percent)),
      },
      remark("teacher", `${terms.lead.one}'s remark`),
      remark("principal", `${terms.head.one}'s remark`),
      {
        id: "section",
        label: terms.section.one,
        icon: <IconSchool />,
        width: 110,
        tone: "secondary",
        render: (row) => row.sectionName ?? "",
      },
      {
        id: "exams",
        label: terms.exam.many,
        icon: <IconPencilRuler />,
        width: 110,
        tone: "secondary",
        render: (row) => (row.examCount === 0 ? "" : row.examCount),
      },
    ];
  }, [editable, overview, scope, set, terms]);

  async function share(next: boolean) {
    await runBusy(async () => {
      try {
        await setShared(classId, scope, next);
        if (overview) {
          set({ ...overview, released: next ? { at: new Date().toISOString(), by: "You" } : null });
        }
        setAsking(false);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (classes.length === 0) {
    return (
      <div
        className={
          "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_center slatepencil-p_6"
        }
      >
        <EmptyList
          mascot="scout"
          title={`No ${many} yet`}
          description={`Add ${lower(terms.group.many)} and ${lower(terms.person.many)}, set up ${lower(terms.exam.many)} and publish their results. ${terms.reportCard.many} gather them.`}
        />
      </div>
    );
  }

  return (
    <>
      <PageActions>
        <Button
          startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
          href={printHref({ classId }, scope, true)}
          target="_blank"
          disabled={!overview || overview.students.length === 0}
        >
          Print all
        </Button>
        {canEdit ? (
          overview?.released ? (
            <Button disabled={!editable || busy} onClick={() => void share(false)}>
              Stop sharing
            </Button>
          ) : (
            <Button
              variant="solid"
              color="accent"
              disabled={!editable || published === 0}
              onClick={() => setAsking(true)}
            >
              Share with {lower(terms.parent.many)}
            </Button>
          )
        ) : null}
      </PageActions>
      <StatStrip
        stats={[
          { label: terms.person.many, value: overview ? String(overview.students.length) : "–" },
          {
            label: `${terms.exam.many} published`,
            value: overview ? `${published} of ${overview.exams.length}` : "–",
          },
          {
            label: `Shared with ${lower(terms.parent.many)}`,
            value: overview ? (overview.released ? "Yes" : "Not yet") : "–",
            hint: overview?.released
              ? `${overview.released.by}, ${formatDate(overview.released.at.slice(0, 10))}`
              : undefined,
          },
        ]}
      />
      <ViewBar
        aria-label={`${terms.reportCard.many} view`}
        start={<ViewName name={overview?.className ?? ""} count={overview?.students.length ?? 0} />}
        end={
          <>
            <ViewBarPicker
              label={terms.group.one}
              title={terms.group.one}
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={classes.map((item) => ({ id: item.id, label: item.name }))}
              value={classId}
              active={false}
              onValueChange={setClassId}
            />
            {years.years.length > 0 ? (
              <ViewBarPicker
                label={terms.academicYear.one}
                title={terms.academicYear.one}
                icon={<IconFilter size="var(--t-icon-size-md)" />}
                options={years.years.map((item) => ({ id: item.id, label: item.name }))}
                value={scope.yearId}
                active={scope.yearId !== (years.currentId ?? "")}
                onValueChange={(yearId) => setScope({ yearId, termId: "" })}
              />
            ) : null}
            {year && year.terms.length > 0 ? (
              <ViewBarPicker
                label="Term"
                title="Term"
                icon={<IconFilter size="var(--t-icon-size-md)" />}
                options={[
                  { id: "", label: "Whole year" },
                  ...year.terms.map((term) => ({ id: term.id, label: term.name })),
                ]}
                value={scope.termId}
                active={scope.termId !== ""}
                onValueChange={(termId) => setScope({ ...scope, termId })}
              />
            ) : null}
          </>
        }
      />
      <div
        className={
          "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
        }
      >
        {loading ? (
          <PanelPlaceholder error={null} />
        ) : error ? (
          <ListFallback error={error} noMatch="" />
        ) : !overview || overview.students.length === 0 ? (
          <ListMessage>
            {overview?.year.status === "upcoming"
              ? `${overview.year.name} has not started, so there is nothing to show.`
              : `No ${person} to show for ${overview?.className ?? "this " + lower(terms.group.one)} in ${overview?.year.name ?? "this " + lower(terms.academicYear.one)}.`}
          </ListMessage>
        ) : (
          <DataGrid
            label={`${overview.className} ${many}`}
            storageKey="report-cards"
            columns={columns}
            rows={overview.students}
            rowName={(row) => row.name}
            onOpen={(id) => window.open(printHref({ studentId: id }, scope), "_blank", "noopener")}
            total={overview.students.length}
            noun={lower(overview.students.length === 1 ? terms.person.one : terms.person.many)}
          />
        )}
      </div>
      <ConfirmDialog
        open={asking}
        title={`Share these ${many}?`}
        body={`${terms.parent.many} of ${overview?.className ?? ""} will be able to read each ${lower(terms.reportCard.one)}, with the remarks written on it. You can stop sharing at any time.`}
        confirmLabel="Share"
        busy={busy}
        onCancel={() => setAsking(false)}
        onConfirm={() => void share(true)}
      />
    </>
  );
}
