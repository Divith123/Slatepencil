import { useState } from "react";

import { Field, Input } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useBusy } from "@/lib/ui/busy";
import { createBook } from "../../_lib/library-api";
import { CATEGORY_LABELS, type BookCategory } from "../../_lib/types";

const CATEGORY_OPTIONS = (Object.keys(CATEGORY_LABELS) as BookCategory[]).map((value) => ({
  value,
  label: CATEGORY_LABELS[value],
}));

/** A new book, added in the side panel. A book on the shelf opens as `BookPanel`. */
export function NewBookPanel({
  onChanged,
  onClose,
}: {
  onChanged: () => void;
  onClose: () => void;
}) {
  const [title, setTitle] = useState("");
  const [author, setAuthor] = useState("");
  const [isbn, setIsbn] = useState("");
  const [category, setCategory] = useState<BookCategory>("fiction");
  const [copies, setCopies] = useState("1");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  async function save() {
    await runBusy(async () => {
      setError(null);
      try {
        await createBook({
          title: title.trim(),
          author: author.trim(),
          isbn: isbn.trim(),
          category,
          copiesTotal: Number(copies) || 1,
        });
        onChanged();
        onClose();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That book could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title="New book"
      submitLabel="Add book"
      busy={busy}
      submitDisabled={title.trim() === ""}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="book-title">Title</Field.Label>
          <Input
            id="book-title"
            value={title}
            onValueChange={setTitle}
            maxLength={200}
            placeholder="The title as it is written on the spine"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="book-author">Author</Field.Label>
          <Input
            id="book-author"
            value={author}
            onValueChange={setAuthor}
            maxLength={120}
            placeholder="Who wrote it"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="book-isbn">ISBN</Field.Label>
          <Input
            id="book-isbn"
            value={isbn}
            onValueChange={setIsbn}
            maxLength={20}
            placeholder="Optional"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Category</Field.Label>
          <OptionSelect
            label="Category"
            value={category}
            options={CATEGORY_OPTIONS}
            onChange={(next) => next && setCategory(next as BookCategory)}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="book-copies">Copies</Field.Label>
          <Input
            id="book-copies"
            inputMode="numeric"
            value={copies}
            onValueChange={setCopies}
            maxLength={4}
          />
        </Field.Root>
      </div>
    </FormPanel>
  );
}
