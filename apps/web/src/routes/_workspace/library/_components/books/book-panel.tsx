import { useCallback, useEffect, useState } from "react";

import {
  Chip,
  DetailSection,
  Heading,
  IconAlignLeft,
  IconBook,
  IconTag,
  IconUser,
  IconUsers,
  SidePanel,
  Text,
} from "@repo/ui";

import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import {
  RecordProperties,
  SelectProperty,
  TextProperty,
} from "@/routes/_components/records/record-properties";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { useFormatDate } from "@/lib/time/date-format-context";
import { fetchBook, fetchOpenLoans, updateBook } from "../../_lib/library-api";
import { CATEGORY_LABELS, type Book, type BookCategory, type Loan } from "../../_lib/types";
import { LoanStatusTag } from "../loan-status-tag";

const CATEGORY_OPTIONS = (Object.keys(CATEGORY_LABELS) as BookCategory[]).map((value) => ({
  value,
  label: CATEGORY_LABELS[value],
}));

/**
 * One title beside the list: its details, each edited in place, how many copies are out and with
 * whom. A new book is added in `NewBookPanel`.
 */
export function BookPanel({
  bookId,
  canEdit,
  canDelete,
  onChanged,
  onDelete,
  onClose,
}: {
  bookId: string;
  canEdit: boolean;
  canDelete: boolean;
  onChanged: () => void;
  onDelete: (book: Book) => void;
  onClose: () => void;
}) {
  const fail = useFailureToast();
  const formatDate = useFormatDate();
  const [book, setBook] = useState<Book | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [out, setOut] = useState<Loan[] | null>(null);

  const load = useCallback(() => {
    fetchBook(bookId)
      .then(setBook)
      .catch((failure: unknown) =>
        setFailed(failure instanceof Error ? failure.message : "That book could not be loaded."),
      );
    fetchOpenLoans(bookId)
      .then(setOut)
      .catch(() => setOut([]));
  }, [bookId]);

  useEffect(() => {
    load();
  }, [load]);

  if (failed) return <PanelPlaceholder error={failed} />;
  if (!book) return <PanelPlaceholder error={null} />;

  /** The server replaces the whole title, so every field goes with the one that changed. */
  async function change(
    changes: Partial<Pick<Book, "title" | "author" | "isbn" | "category" | "copiesTotal">>,
  ) {
    const next = { ...book!, ...changes };
    setBook(
      await updateBook(book!.id, {
        title: next.title,
        author: next.author,
        isbn: next.isbn,
        category: next.category,
        copiesTotal: next.copiesTotal,
      }),
    );
    onChanged();
  }

  const lent = book.copiesTotal - book.copiesAvailable;

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconBook size="var(--t-icon-size-md)" />}>
            {book.title}
          </Chip>
        }
        menu={
          canDelete
            ? {
                optionsLabel: "Book options",
                deleteLabel: "Remove book",
                onDelete: () => onDelete(book),
              }
            : undefined
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {book.title}
          </Heading>
        </div>
        <RecordProperties disabled={!canEdit} onError={fail}>
          <TextProperty
            icon={<IconAlignLeft />}
            label="Title"
            value={book.title}
            onSave={async (title) => {
              if (title.trim() === "") throw new Error("Give the book a title.");
              await change({ title: title.trim() });
            }}
          />
          <TextProperty
            icon={<IconUser />}
            label="Author"
            value={book.author}
            placeholder="Who wrote it"
            onSave={(author) => change({ author: author.trim() })}
          />
          <TextProperty
            icon={<IconTag />}
            label="ISBN"
            value={book.isbn}
            placeholder="Optional"
            onSave={(isbn) => change({ isbn: isbn.trim() })}
          />
          <SelectProperty
            icon={<IconBook />}
            label="Category"
            value={book.category}
            options={CATEGORY_OPTIONS}
            onSave={async (next) => {
              if (next) await change({ category: next as BookCategory });
            }}
          />
          <TextProperty
            icon={<IconUsers />}
            label="Copies"
            value={String(book.copiesTotal)}
            onSave={async (text) => {
              const copies = Number(text);
              if (!Number.isInteger(copies) || copies < 1 || copies > 9999) {
                throw new Error("Copies must be a whole number from 1 to 9999.");
              }
              await change({ copiesTotal: copies });
            }}
          />
        </RecordProperties>

        <DetailSection title="On loan">
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-px_3"
            }
          >
            <Text color="tertiary">
              {`${book.copiesAvailable} of ${book.copiesTotal} ${book.copiesTotal === 1 ? "copy is" : "copies are"} on the shelf${lent > 0 ? `, ${lent} out` : ""}.`}
            </Text>
            {out === null ? (
              <Text color="tertiary">Loading…</Text>
            ) : out.length === 0 ? (
              <Text color="tertiary">Every copy is on the shelf.</Text>
            ) : (
              <ul
                className={
                  "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-p_0"
                }
              >
                {out.map((loan) => (
                  <li
                    key={loan.id}
                    className={
                      "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2"
                    }
                  >
                    <Text className={"slatepencil-min-w_0px slatepencil-flex_1"}>
                      {loan.studentName}
                    </Text>
                    <Text color="tertiary">{`due ${formatDate(loan.dueOn)}`}</Text>
                    <LoanStatusTag status={loan.status} />
                  </li>
                ))}
              </ul>
            )}
          </div>
        </DetailSection>
      </SidePanel.Body>
    </>
  );
}
