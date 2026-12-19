import { IconLayers, ViewBarPicker } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import { deleteBook, fetchBooks } from "../../_lib/library-api";
import { CATEGORY_LABELS, type Book, type BookCategory } from "../../_lib/types";
import { BookPanel } from "./book-panel";
import { NewBookPanel } from "./new-book-panel";
import { BooksTable } from "./books-table";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

type Panel = { kind: "book"; id?: string } | { kind: "import" } | null;

const DEFAULT_FILTERS = { q: "", category: "" };

const CATEGORY_OPTIONS: { id: BookCategory | ""; label: string }[] = [
  { id: "", label: "All categories" },
  ...(Object.keys(CATEGORY_LABELS) as BookCategory[]).map((id) => ({
    id,
    label: CATEGORY_LABELS[id],
  })),
];

function CategoryButton({ value, onChange }: { value: string; onChange: (next: string) => void }) {
  return (
    <ViewBarPicker
      label="Category"
      title="Category"
      icon={<IconLayers size="var(--t-icon-size-md)" />}
      options={CATEGORY_OPTIONS}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(String(next))}
    />
  );
}

/** The catalogue: one title per row, with the copies on the shelf beside it. */
export function BooksView({
  initial,
  canWrite,
  canDelete,
}: {
  initial: { books: Book[]; total: number };
  canWrite: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const list = usePagedList({
    initial: { items: initial.books, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchBooks,
    failure: "The books could not be loaded.",
  });
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(null);

  const removal = useRemoval<Book>({
    remove: (item) => deleteBook(item.id),
    onRemoved: (item) => {
      list.remove([item.id]);
      if (panel?.kind === "book" && panel.id === item.id) setPanel(null);
    },
  });

  const { items, total, query } = list;
  const filtered = query.q !== "" || query.category !== "";
  const empty = total === 0 && !filtered && !list.loading;

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="New book" onClick={() => setPanel({ kind: "book" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="owl"
            title="No books yet"
            description={`Catalogue the ${lower(terms.institution.one)} library, then lend copies from here.`}
            actions={[
              canWrite && {
                label: "Import from a spreadsheet",
                onClick: () => setPanel({ kind: "import" }),
              },
              canWrite && { label: "Add a book", onClick: () => setPanel({ kind: "book" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Books view",
        start: <ViewName name="All books" count={total.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch
              label="Search books"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <CategoryButton
              value={query.category}
              onChange={(next) => list.setFilter("category", next)}
            />
            {canWrite ? (
              <BulkImportMenu kind="books" onImport={() => setPanel({ kind: "import" })} />
            ) : undefined}
          </>
        ),
        details:
          query.category !== "" ? (
            <FilterChip
              name="Category"
              label={CATEGORY_LABELS[query.category as BookCategory] ?? query.category}
              onClear={() => list.setFilter("category", "")}
            />
          ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "import" ? "Import books" : "Book",
        content:
          shown?.kind === "book" && shown.id ? (
            <BookPanel
              key={shown.id}
              bookId={shown.id}
              canEdit={canWrite}
              canDelete={canDelete}
              onChanged={() => void list.reload()}
              onDelete={(book) => removal.ask(book)}
              onClose={closePanel}
            />
          ) : shown?.kind === "book" ? (
            <NewBookPanel key="new" onChanged={() => void list.reload()} onClose={closePanel} />
          ) : shown?.kind === "import" ? (
            <BulkImportPanel
              kind="books"
              onImported={() => void list.reload()}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        "Remove book",
        (item) => `"${item.title}" and every loan it has will be deleted for good.`,
        "Remove book",
      )}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No books match this search." />
      ) : (
        <BooksTable
          books={items}
          total={total}
          openId={panel?.kind === "book" ? (panel.id ?? null) : null}
          hasMore={items.length < total}
          pending={list.loading}
          onOpen={(id) => setPanel({ kind: "book", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
