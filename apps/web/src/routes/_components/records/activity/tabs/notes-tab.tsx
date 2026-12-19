import { useState } from "react";

import {
  Button,
  Card,
  Heading,
  IconEdit,
  IconPlus,
  IconTrash,
  Input,
  Text,
  Textarea,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RowActionsMenu } from "@/routes/_components/lists/controls/row-actions-menu";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { relativeTime } from "@/lib/time/dates";
import {
  createNote,
  deleteNote,
  fetchNotes,
  updateNote,
  type Note,
  type RecordRef,
} from "../data/activity-api";
import { InlineForm } from "../editing/inline-form";
import { TabActions } from "../editing/tab-actions";
import { useCollection } from "../data/use-collection";
import { useSave } from "../editing/use-save";

function NoteForm({
  initial,
  onSave,
  onCancel,
}: {
  initial?: Note;
  onSave: (input: { title: string; body: string }) => Promise<void>;
  onCancel: () => void;
}) {
  const [title, setTitle] = useState(initial?.title ?? "");
  const [body, setBody] = useState(initial?.body ?? "");
  const save = useSave();
  const empty = title.trim() === "" && body.trim() === "";

  return (
    <InlineForm
      label={initial ? "Edit note" : "New note"}
      submitLabel={initial ? "Save" : "Add note"}
      busy={save.busy}
      submitDisabled={empty}
      error={save.error}
      onCancel={onCancel}
      onSubmit={() => void save.run(() => onSave({ title, body }))}
    >
      <Input
        size="sm"
        autoComplete="off"
        aria-label="Note title"
        placeholder="Title (optional)"
        value={title}
        onValueChange={(next) => {
          setTitle(next);
          save.clear();
        }}
      />
      <Textarea
        size="sm"
        resize="auto"
        maxRows={12}
        aria-label="Note"
        placeholder="Write the note"
        value={body}
        onValueChange={(next) => {
          setBody(next);
          save.clear();
        }}
      />
    </InlineForm>
  );
}

/** Notes kept on a record, newest first. Paragraphs and lists survive as they were typed. */
export function NotesTab({
  record,
  canEdit,
  onChanged,
}: {
  record: RecordRef;
  canEdit: boolean;
  onChanged: () => void;
}) {
  const notes = useCollection<Note>(() => fetchNotes(record));
  const [editing, setEditing] = useState<string | "new" | null>(null);
  const removal = useRemoval<Note>({
    remove: (note) => deleteNote(record, note.id),
    onRemoved: (note) => {
      notes.drop(note.id);
      onChanged();
    },
  });

  if (notes.status !== "ready") return <PanelPlaceholder error={notes.error} />;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"
      }
    >
      {canEdit && editing !== "new" && notes.items.length > 0 ? (
        <TabActions>
          <Button
            size="sm"
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={() => setEditing("new")}
          >
            New note
          </Button>
        </TabActions>
      ) : null}
      {editing === "new" ? (
        <NoteForm
          onCancel={() => setEditing(null)}
          onSave={async (input) => {
            notes.add(await createNote(record, input));
            setEditing(null);
            onChanged();
          }}
        />
      ) : null}
      {notes.items.length === 0 && editing !== "new" ? (
        <EmptyList
          mascot="mouse"
          title="No notes yet"
          description="Notes you add about this record are kept here."
          actions={[canEdit && { label: "New note", onClick: () => setEditing("new") }]}
        />
      ) : null}
      {notes.items.map((note) =>
        editing === note.id ? (
          <NoteForm
            key={note.id}
            initial={note}
            onCancel={() => setEditing(null)}
            onSave={async (input) => {
              notes.replace(await updateNote(record, note.id, input));
              setEditing(null);
            }}
          />
        ) : (
          <Card.Root key={note.id} width="full">
            <Card.Content className="group">
              <article
                aria-label={note.title || "Note"}
                className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
              >
                <div
                  className={
                    "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_2"
                  }
                >
                  {note.title ? (
                    <Heading level={4} size="sm">
                      {note.title}
                    </Heading>
                  ) : (
                    <span />
                  )}
                  {note.canManage && canEdit ? (
                    <RowActionsMenu
                      label={`Options for note ${note.title || "without a title"}`}
                      actions={[
                        {
                          id: "edit",
                          label: "Edit",
                          icon: <IconEdit size="var(--t-icon-size-md)" />,
                          onSelect: () => setEditing(note.id),
                        },
                        {
                          id: "delete",
                          label: "Delete",
                          danger: true,
                          icon: <IconTrash size="var(--t-icon-size-md)" />,
                          onSelect: () => removal.ask(note),
                        },
                      ]}
                    />
                  ) : null}
                </div>
                {note.body ? (
                  <Text
                    color="secondary"
                    render={
                      <p
                        className={
                          "slatepencil-m_0 slatepencil-ov-wrap_break-word slatepencil-white-space_pre-wrap"
                        }
                      />
                    }
                  >
                    {note.body}
                  </Text>
                ) : null}
                <Text color="tertiary">
                  {`${note.createdByName} · ${relativeTime(note.createdAt)}${Date.parse(note.updatedAt) > Date.parse(note.createdAt) ? " · edited" : ""}`}
                </Text>
              </article>
            </Card.Content>
          </Card.Root>
        ),
      )}
      <ConfirmDialog
        {...removal.dialog(
          "Delete this note?",
          (note) =>
            note.title
              ? `“${note.title}” will be deleted for good.`
              : "The note will be deleted for good.",
          "Delete",
        )}
      />
    </div>
  );
}
