import { useMemo } from "react";

import { IconAlignLeft, IconBook, IconLayers, IconTag, IconUser, Tag, Text } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { CATEGORY_LABELS } from "../../_lib/types";
import type { Book } from "../../_lib/types";

/** The catalogue as a table: one row per title, with how many copies are on the shelf. */
export function BooksTable({
  books,
  total,
  openId,
  hasMore,
  onOpen,
  onEndReached,
  pending,
}: {
  books: Book[];
  total: number;
  openId: string | null;
  hasMore: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
  pending?: boolean;
}) {
  const columns = useMemo<GridColumn<Book>[]>(
    () => [
      {
        id: "title",
        label: "Title",
        icon: <IconBook />,
        width: 260,
        primary: true,
        render: (book) => <Text weight="medium">{book.title}</Text>,
      },
      {
        id: "author",
        label: "Author",
        icon: <IconUser />,
        width: 180,
        tone: "secondary",
        render: (book) => <Text color="secondary">{book.author || "—"}</Text>,
      },
      {
        id: "isbn",
        label: "ISBN",
        icon: <IconAlignLeft />,
        width: 150,
        tone: "secondary",
        render: (book) => <Text color="secondary">{book.isbn || "—"}</Text>,
      },
      {
        id: "category",
        label: "Category",
        icon: <IconLayers />,
        width: 130,
        render: (book) => <Tag color="gray">{CATEGORY_LABELS[book.category] ?? book.category}</Tag>,
      },
      {
        id: "copies",
        label: "On the shelf",
        icon: <IconTag />,
        width: 120,
        render: (book) => (
          <Text color={book.copiesAvailable === 0 ? "danger" : "secondary"}>
            {`${book.copiesAvailable} of ${book.copiesTotal}`}
          </Text>
        ),
      },
    ],
    [],
  );

  return (
    <DataGrid
      label="Books"
      storageKey="library-books"
      columns={columns}
      rows={books}
      rowName={(book) => book.title}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={total === 1 ? "book" : "books"}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
