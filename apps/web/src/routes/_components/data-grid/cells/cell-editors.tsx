import { useEffect, useRef, useState } from "react";

import { DatePickerCalendar, Dropdown, Input, Popover } from "@repo/ui";

import type { GridEditor } from "../grid-types";
import { useDateOrder } from "@/lib/time/date-format-context";

/** Where the cursor goes once a cell has been changed. */
export type AfterEdit = "stay" | "down" | "next" | "previous";

interface EditorProps<Row, Kind extends GridEditor<Row>["kind"]> {
  row: Row;
  editor: Extract<GridEditor<Row>, { kind: Kind }>;
  /** The cell the editor belongs to; popups open under it. */
  anchor: HTMLElement | null;
  /** The character that opened the editor, which starts the text. */
  seed?: string | null;
  onCommit: (value: string | null, then: AfterEdit) => void;
  onCancel: () => void;
}

function TextEditor<Row>({
  row,
  editor,
  seed = null,
  onCommit,
  onCancel,
}: EditorProps<Row, "text">) {
  const original = editor.value(row);
  const [draft, setDraft] = useState(seed ?? original);
  const input = useRef<HTMLInputElement>(null);
  const done = useRef(false);

  useEffect(() => {
    const element = input.current;
    if (!element) return;
    element.focus();
    if (seed !== null) element.setSelectionRange(element.value.length, element.value.length);
    else element.select();
  }, [seed]);

  function finish(then: AfterEdit) {
    if (done.current) return;
    done.current = true;
    const next = draft.trim();
    if (next === original.trim() || (next === "" && !editor.clearable)) onCancel();
    else onCommit(next, then);
  }

  return (
    <Input
      ref={input}
      size="sm"
      type={editor.type ?? "text"}
      aria-label={editor.label}
      value={draft}
      onValueChange={setDraft}
      onBlur={() => finish("stay")}
      onKeyDown={(event) => {
        if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
        if (event.key === "Enter") {
          event.preventDefault();
          finish("down");
        } else if (event.key === "Tab") {
          event.preventDefault();
          finish(event.shiftKey ? "previous" : "next");
        } else if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          done.current = true;
          onCancel();
        }
      }}
    />
  );
}

/** More choices than this and a search box appears above them. */
const SEARCH_FROM = 8;

function SelectEditor<Row>({
  row,
  editor,
  anchor,
  onCommit,
  onCancel,
}: EditorProps<Row, "select">) {
  const [search, setSearch] = useState("");
  const options = editor.options(row);
  const value = editor.value(row);
  const query = search.trim().toLowerCase();
  const shown = options.filter((option) => option.label.toLowerCase().includes(query));

  return (
    <Dropdown.Root
      type="picker"
      open
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
    >
      <Dropdown.Content anchor={anchor} align="start" sideOffset={0} width={220}>
        {options.length > SEARCH_FROM ? (
          <>
            <Dropdown.Search
              value={search}
              placeholder="Search"
              aria-label={`Search ${editor.label.toLowerCase()}`}
              onValueChange={setSearch}
            />
            <Dropdown.Separator />
          </>
        ) : null}
        <Dropdown.Section overflow="scroll">
          {editor.clearLabel && query === "" ? (
            <Dropdown.OptionItem
              selected={value === null}
              indicator="check"
              onSelect={() => onCommit(null, "stay")}
            >
              {editor.clearLabel}
            </Dropdown.OptionItem>
          ) : null}
          {shown.map((option) => (
            <Dropdown.OptionItem
              key={option.value}
              selected={option.value === value}
              indicator="check"
              onSelect={() => onCommit(option.value, "stay")}
            >
              {option.label}
            </Dropdown.OptionItem>
          ))}
        </Dropdown.Section>
        {shown.length === 0 ? <Dropdown.Empty>No matches</Dropdown.Empty> : null}
      </Dropdown.Content>
    </Dropdown.Root>
  );
}

function DateEditor<Row>({ row, editor, anchor, onCommit, onCancel }: EditorProps<Row, "date">) {
  const dateOrder = useDateOrder();
  return (
    <Popover.Root
      open
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
    >
      <Popover.Popup anchor={anchor} side="bottom" align="start" sideOffset={0}>
        <DatePickerCalendar
          value={editor.value(row)}
          dateFormat={dateOrder}
          weekStartsOn={1}
          maxDate={editor.maxDate}
          clear={editor.clearable === true ? "allowed" : "none"}
          onClear={() => onCommit(null, "stay")}
          onSelect={(next) => onCommit(next, "stay")}
        />
      </Popover.Popup>
    </Popover.Root>
  );
}

export type CellEditorProps<Row> = Omit<EditorProps<Row, GridEditor<Row>["kind"]>, "editor"> & {
  editor: GridEditor<Row>;
};

/** The control that changes a cell in place, chosen by what kind of value the cell holds. */
export function CellEditor<Row>({
  row,
  editor,
  anchor,
  seed,
  onCommit,
  onCancel,
}: CellEditorProps<Row>) {
  switch (editor.kind) {
    case "text":
      return (
        <TextEditor
          row={row}
          editor={editor}
          anchor={anchor}
          seed={seed}
          onCommit={onCommit}
          onCancel={onCancel}
        />
      );
    case "select":
      return (
        <SelectEditor
          row={row}
          editor={editor}
          anchor={anchor}
          onCommit={onCommit}
          onCancel={onCancel}
        />
      );
    case "date":
      return (
        <DateEditor
          row={row}
          editor={editor}
          anchor={anchor}
          onCommit={onCommit}
          onCancel={onCancel}
        />
      );
  }
}
