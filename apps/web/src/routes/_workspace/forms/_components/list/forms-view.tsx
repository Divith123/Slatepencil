import { useRouter } from "@/lib/nav";

import type { FormListDto } from "@/lib/domain/forms";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRecordPanel } from "@/lib/lists/record-list";
import { usePhrase } from "@/lib/institution/terms-context";
import { useFormList } from "../../_lib/use-form-list";
import { FormFilterChips, FormFilters } from "./form-filters";
import { useFormColumns } from "./form-columns";
import { NewFormPanel } from "./new-form-panel";

/** Forms and surveys: what is out and waiting for answers, what is being written, and what has closed. */
export function FormsView({ initial, canEdit }: { initial: FormListDto; canEdit: boolean }) {
  const router = useRouter();
  const say = usePhrase();
  const list = useFormList(initial);
  const columns = useFormColumns();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);

  const { forms, total, counts, query } = list;
  const narrowed = Object.values(list.filters).some((value) => value !== "") || query.q !== "";
  const empty = total === 0 && !narrowed && !list.loading && !list.error;

  return (
    <RecordListLayout
      actions={
        canEdit ? <NewRecordButton label="New form" onClick={() => setPanel("new")} /> : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="cat"
            title="No forms yet"
            description={say(
              "Ask the {guardian.many} of your {person.many} what they think, collect details for a trip, or get their permission. Each question says why it is asked, and answers are erased when their time is up.",
            )}
            actions={[canEdit && { label: "New form", onClick: () => setPanel("new") }]}
          />
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            { label: "Taking answers", value: counts.open.toLocaleString("en-US") },
            {
              label: "Waiting to be answered",
              value: counts.waiting.toLocaleString("en-US"),
              hint: "Across the forms taking answers",
            },
            { label: "Answered", value: counts.answered.toLocaleString("en-US") },
            { label: "Drafts", value: counts.draft.toLocaleString("en-US") },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Forms view",
        start: <ViewName name="Forms" count={total.toLocaleString("en-US")} />,
        end: <FormFilters list={list} />,
        details: narrowed ? <FormFilterChips list={list} /> : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "New form",
        content:
          shown === "new" ? (
            <NewFormPanel
              onClose={closePanel}
              onCreated={(created) => router.push(`/forms/${created.id}`)}
            />
          ) : null,
      }}
    >
      {forms.length === 0 && !list.loading ? (
        <ListFallback
          error={list.error}
          noMatch={narrowed ? "No forms match these filters." : "There are no forms to show."}
        />
      ) : (
        <DataGrid
          label="Forms"
          storageKey="forms"
          columns={columns}
          rows={forms}
          rowName={(row) => row.name}
          onOpen={(id) => router.push(`/forms/${id}`)}
          total={total}
          noun={total === 1 ? "form" : "forms"}
          hasMore={forms.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
