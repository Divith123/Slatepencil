import { Fragment, useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";
import { sumProgress, type SyllabusDto } from "@/lib/domain/curriculum";
import {
  IconAlignLeft,
  IconBook,
  IconCalendar,
  IconChartBar,
  IconSchool,
  IconTag,
  Tag,
  ViewBarPicker,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { FilterChip } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { usePanelOpening } from "@/lib/lists/record-list";
import { relativeTime } from "@/lib/time/dates";
import type { CurriculumYear } from "../_lib/load";
import { NewSyllabusPanel } from "./new-syllabus-panel";
import { ProgressLine } from "./progress";

type Row = SyllabusDto & { mine: boolean };

const SHOW = [
  { id: "all", label: "Every syllabus" },
  { id: "mine", label: "What I teach" },
  { id: "behind", label: "Behind plan" },
];

/**
 * The syllabi of one year: each class and subject with how far it is taught, what is behind, and
 * the lessons on the timetable that have no plan yet.
 */
export function CurriculumView({ curriculum }: { curriculum: CurriculumYear }) {
  const terms = useTerms();
  const say = usePhrase();
  const router = useRouter();
  const { year, years, syllabi, toPlan } = curriculum;
  const [show, setShow] = useState(syllabi.some((one) => one.mine) ? "mine" : "all");
  const [adding, setAdding] = useState(false);
  const opening = usePanelOpening(adding);
  const label = terms.modules.curriculum;

  const rows = useMemo(
    () =>
      syllabi.filter((one) =>
        show === "mine" ? one.mine : show === "behind" ? one.progress.behind > 0 : true,
      ),
    [syllabi, show],
  );
  const total = sumProgress(syllabi.map((one) => one.progress));

  const columns = useMemo<GridColumn<Row>[]>(
    () => [
      {
        id: "subject",
        label: terms.subject.one,
        icon: <IconBook />,
        width: 200,
        primary: true,
        render: (row) => row.subject.name,
      },
      {
        id: "class",
        label: terms.group.one,
        icon: <IconSchool />,
        width: 160,
        tone: "secondary",
        render: (row) =>
          row.sectionCount > 1 ? `${row.class.name} (${row.sectionCount})` : row.class.name,
      },
      {
        id: "progress",
        label: "Progress",
        icon: <IconChartBar />,
        width: 240,
        render: (row) => (
          <ProgressLine progress={row.progress} label={`${row.subject.name}, ${row.class.name}`} />
        ),
      },
      {
        id: "plan",
        label: "Plan",
        icon: <IconTag />,
        width: 170,
        render: (row) =>
          row.published === null ? (
            <Tag color="gray" weight="medium">
              Not published
            </Tag>
          ) : (
            <span className={"slatepencil-d_flex slatepencil-gap_1"}>
              <Tag color="green" weight="medium">{`Version ${row.published}`}</Tag>
              {row.hasDraft ? (
                <Tag color="sky" weight="medium">
                  Draft
                </Tag>
              ) : null}
            </span>
          ),
      },
      {
        id: "updated",
        label: "Changed",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        render: (row) => relativeTime(row.updatedAt),
      },
    ],
    [terms],
  );

  const yearOptions = years.map((one) => ({ id: one.id, label: one.name }));
  const canAdd = toPlan.length > 0 && year !== null && !year.locked;

  return (
    <RecordListLayout
      actions={
        canAdd ? (
          <NewRecordButton label="New syllabus" onClick={() => setAdding(true)} />
        ) : undefined
      }
      lead={
        syllabi.length > 0 ? (
          <StatStrip
            stats={[
              { label: "Topics covered", value: `${total.covered} of ${total.total}` },
              { label: "Behind plan", value: String(total.behind), hint: "Past their planned day" },
              {
                label: "Not planned yet",
                value: String(toPlan.length),
                hint: "Lessons on the timetable",
              },
            ]}
          />
        ) : undefined
      }
      empty={
        syllabi.length === 0 ? (
          <EmptyList
            mascot="hedgehog"
            title={year ? `No syllabus for ${year.name} yet` : say("Add {an academicYear} first")}
            description={
              year
                ? say(
                    "Plan what each {group} learns in each {subject}: units, topics and the day each should be taught by. Then mark topics as they are taught.",
                  )
                : say("A syllabus belongs to {an academicYear}, so the year comes first.")
            }
            actions={[
              canAdd && { label: "New syllabus", onClick: () => setAdding(true) },
              !year && { label: say("Add {an academicYear}"), href: "/settings/academic-years" },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${label} view`,
        start: <ViewName name={label} count={rows.length.toLocaleString("en-US")} />,
        end: (
          <>
            {yearOptions.length > 1 && year ? (
              <ViewBarPicker
                label={terms.academicYear.one}
                title={terms.academicYear.one}
                icon={<IconCalendar size="var(--t-icon-size-md)" />}
                options={yearOptions}
                value={year.id}
                active={false}
                onValueChange={(next) => router.push(`/curriculum?year=${String(next)}`)}
              />
            ) : null}
            <ViewBarPicker
              label="Show"
              title="Show"
              icon={<IconAlignLeft size="var(--t-icon-size-md)" />}
              options={SHOW}
              value={show}
              active={show !== "all"}
              onValueChange={(next) => setShow(String(next))}
            />
          </>
        ),
        details:
          show !== "all" ? (
            <FilterChip
              name="Show"
              label={SHOW.find((one) => one.id === show)?.label ?? show}
              onClear={() => setShow("all")}
            />
          ) : undefined,
      }}
      panel={{
        open: adding,
        label: "New syllabus",
        content: (
          <Fragment key={opening}>
            {adding && year ? (
              <NewSyllabusPanel
                yearId={year.id}
                yearName={year.name}
                pairs={toPlan}
                onCreated={(made) => router.push(`/curriculum/${made.id}?tab=plan`)}
                onClose={() => setAdding(false)}
              />
            ) : null}
          </Fragment>
        ),
      }}
    >
      {rows.length === 0 ? (
        <EmptyList
          mascot="pug"
          title={show === "mine" ? say("No syllabus for what you teach") : "Nothing is behind plan"}
          description={
            show === "mine"
              ? say(
                  "A syllabus shows here once it is planned for a {group} you teach by the timetable.",
                )
              : "Every topic whose day has come has been taught."
          }
          actions={[{ label: "Show every syllabus", onClick: () => setShow("all") }]}
        />
      ) : (
        <DataGrid
          label={label}
          storageKey="curriculum"
          columns={columns}
          rows={rows}
          rowName={(row) => `${row.subject.name}, ${row.class.name}`}
          onOpen={(id) => router.push(`/curriculum/${id}`)}
          total={rows.length}
          noun={rows.length === 1 ? "syllabus" : "syllabi"}
        />
      )}
    </RecordListLayout>
  );
}
