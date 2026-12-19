import { Fragment, useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { IconAlignLeft, IconCalendar, IconLayers, IconTag, Section } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { NewRecordButton } from "@/routes/_components/records/layout/record-list-layout";
import { RecordSidePanel } from "@/routes/_components/records/layout/record-side-panel";
import { lower } from "@/lib/institution/terms";
import { usePanelOpening, useRecordPanel } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { SettingsPage } from "../../../_components/settings-page";
import type { AcademicYear, YearSuggestion } from "../../_lib/types";
import { NewYearPanel } from "./new-year-panel";
import { YearTag } from "../year-tag";

/** The institution's academic years, newest first. Each opens on a page of its own. */
export function YearsView({
  years,
  suggestion,
}: {
  years: AcademicYear[];
  suggestion: YearSuggestion | null;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const router = useRouter();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);
  const opening = usePanelOpening(panel !== null);
  const one = lower(terms.academicYear.one);
  const many = lower(terms.academicYear.many);

  const columns = useMemo<GridColumn<AcademicYear>[]>(
    () => [
      {
        id: "name",
        label: terms.academicYear.one,
        icon: <IconAlignLeft />,
        width: 240,
        primary: true,
        render: (row) => row.name,
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 130,
        render: (row) => <YearTag status={row.status} />,
      },
      {
        id: "starts",
        label: "Starts",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        render: (row) => formatDate(row.startDate),
      },
      {
        id: "ends",
        label: "Ends",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        render: (row) => formatDate(row.endDate),
      },
      {
        id: "terms",
        label: "Terms",
        icon: <IconLayers />,
        width: 100,
        tone: "secondary",
        render: (row) => (row.counts.periods === 0 ? "" : row.counts.periods),
      },
    ],
    [terms.academicYear.one, formatDate],
  );

  return (
    <SettingsPage
      title={terms.academicYear.many}
      description={`${terms.exam.many} and ${lower(terms.reportCard.many)} are kept by ${one}.`}
    >
      <Section.Root>
        <Section.Header
          title={`All ${many}`}
          description="Newest first, and each one opens on a page of its own."
          adornment={<NewRecordButton label={`New ${one}`} onClick={() => setPanel("new")} />}
        />
        {years.length === 0 ? (
          <EmptyList
            mascot="sheep"
            title={`No ${one} yet`}
            description={`Add the first ${one}, and the ${many} that follow will be offered in turn.`}
            actions={[{ label: `Add ${suggestion?.name ?? one}`, onClick: () => setPanel("new") }]}
          />
        ) : (
          <DataGrid
            label={terms.academicYear.many}
            storageKey="academic-years"
            columns={columns}
            rows={years}
            rowName={(row) => row.name}
            onOpen={(id) => router.push(`/settings/academic-years/${id}`)}
            total={years.length}
            noun={years.length === 1 ? one : many}
          />
        )}
      </Section.Root>

      <RecordSidePanel open={panel !== null} label={`New ${one}`}>
        <Fragment key={opening}>
          {shown === "new" ? (
            <NewYearPanel
              suggestion={suggestion}
              onClose={closePanel}
              onCreated={(created) => router.push(`/settings/academic-years/${created.id}`)}
            />
          ) : null}
        </Fragment>
      </RecordSidePanel>
    </SettingsPage>
  );
}
