import { useRouter } from "@/lib/nav";

import type { PaperDrawListDto } from "@/lib/domain/questions";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import type { SubjectChoice } from "../../_lib/types";
import { usePaperList } from "../../_lib/blueprints/use-paper-list";
import { SubjectChip, SubjectPicker } from "../subject-controls";
import { usePaperColumns } from "./paper-columns";

/** Every paper drawn from a blueprint, newest first. */
export function PaperListView({
  initial,
  subjects,
}: {
  initial: PaperDrawListDto;
  subjects: SubjectChoice[];
}) {
  const router = useRouter();
  const list = usePaperList(initial);
  const columns = usePaperColumns();
  const { papers, total } = list;
  const { subjectId } = list.filters;
  const empty = total === 0 && subjectId === "" && !list.loading && !list.error;

  return (
    <RecordListLayout
      empty={
        empty ? (
          <EmptyList
            mascot="skater"
            title="No papers drawn yet"
            description="Papers are drawn from an approved blueprint, from the Blueprints tab. Each one keeps the exact versions of the questions it drew."
            actions={[{ label: "Go to blueprints", href: "/questions/blueprints" }]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Papers view",
        start: <ViewName name="Papers" count={total.toLocaleString("en-US")} />,
        end: (
          <SubjectPicker
            subjects={subjects}
            value={subjectId}
            onChange={(next) => list.setFilter("subjectId", next)}
          />
        ),
        details:
          subjectId !== "" ? (
            <SubjectChip
              subjects={subjects}
              value={subjectId}
              onClear={() => list.setFilter("subjectId", "")}
            />
          ) : undefined,
      }}
      panel={{ open: false, label: "", content: null }}
    >
      {papers.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No papers have been drawn for this filter." />
      ) : (
        <DataGrid
          label="Papers"
          storageKey="question-papers"
          columns={columns}
          rows={papers}
          rowName={(row) => row.name}
          onOpen={(id) => router.push(`/questions/papers/${id}`)}
          total={total}
          noun={total === 1 ? "paper" : "papers"}
          hasMore={papers.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
