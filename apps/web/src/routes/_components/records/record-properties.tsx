import { createContext, use, useEffect, useMemo, useState, type ReactNode } from "react";

import { DatePickerCalendar, InlineInput, PropertyList, useInlineEdit } from "@repo/ui";

import { OptionSelect, type SelectOption } from "../forms/fields/option-select";
import { useDateOrder } from "@/lib/time/date-format-context";

interface BaseProps {
  icon: ReactNode;
  label: string;
  placeholder?: string;
}

interface Editing {
  /** Read-only: the values show, but pressing them does nothing. */
  disabled: boolean;
  onError: (failure: unknown) => void;
}

const EditingContext = createContext<Editing>({ disabled: true, onError: () => undefined });

/**
 * The fields of a record. Say once whether the viewer may change them and where failures are
 * reported; every property inside follows.
 */
export function RecordProperties({
  disabled,
  onError,
  children,
}: Editing & { children: ReactNode }) {
  const value = useMemo(() => ({ disabled, onError }), [disabled, onError]);

  return (
    <EditingContext value={value}>
      <PropertyList.Root>{children}</PropertyList.Root>
    </EditingContext>
  );
}

/** What the three kinds of property share: the label, the value as read, and the editor. */
function EditableProperty({
  base,
  onEdit,
  editing,
  editor,
  children,
}: {
  base: BaseProps;
  onEdit: (() => void) | undefined;
  editing: boolean;
  editor: ReactNode;
  children: ReactNode;
}) {
  return (
    <PropertyList.Property
      icon={base.icon}
      label={base.label}
      placeholder={base.placeholder}
      onEdit={onEdit}
      editing={editing}
      editor={editor}
    >
      {children}
    </PropertyList.Property>
  );
}

/** A line of text that is edited in place; Enter or leaving saves, Escape puts it back. */
export function TextProperty({
  value,
  display,
  onSave,
  ...base
}: BaseProps & {
  value: string;
  /** How the value reads when it is not being edited; defaults to the value itself. */
  display?: ReactNode;
  onSave: (next: string) => Promise<void>;
}) {
  const { disabled, onError } = use(EditingContext);
  const edit = useInlineEdit({ value, disabled, whenEmpty: "allow", onSave, onError });

  return (
    <EditableProperty
      base={base}
      onEdit={disabled ? undefined : edit.start}
      editing={edit.editing}
      editor={
        <InlineInput
          size="sm"
          aria-label={base.label}
          value={edit.draft}
          onValueChange={edit.setDraft}
          onBlur={() => void edit.commit()}
          onKeyDown={edit.handleKeyDown}
        />
      }
    >
      {value === "" ? null : (display ?? value)}
    </EditableProperty>
  );
}

/** A choice from a short list, opened in place. `null` is "nothing chosen". */
export function SelectProperty({
  value,
  options,
  disabled: disabledProp = false,
  noneLabel,
  onSave,
  children,
  ...base
}: BaseProps & {
  value: string | null;
  options: readonly SelectOption[];
  /** Read-only on top of the record being read-only, for example while a class is not chosen. */
  disabled?: boolean;
  /** The entry that clears the choice; leave out when a value is required. */
  noneLabel?: string;
  onSave: (next: string | null) => Promise<void>;
  /** How the chosen value reads; defaults to its label. */
  children?: ReactNode;
}) {
  const { disabled: readOnly, onError } = use(EditingContext);
  const disabled = readOnly || disabledProp;
  const [editing, setEditing] = useState(false);
  const chosen = options.find((option) => option.value === value);

  return (
    <EditableProperty
      base={base}
      onEdit={disabled ? undefined : () => setEditing(true)}
      editing={editing}
      editor={
        <OptionSelect
          size="sm"
          label={base.label}
          defaultOpen
          value={value}
          options={options}
          noneLabel={noneLabel}
          onOpenChange={(open) => !open && setEditing(false)}
          onChange={(next) => {
            setEditing(false);
            if (next !== value) onSave(next).catch(onError);
          }}
        />
      }
    >
      {value === null && children === undefined ? null : (children ?? chosen?.label ?? value)}
    </EditableProperty>
  );
}

/** A date picked from a calendar, opened in place. Values are `YYYY-MM-DD`. */
export function DateProperty({
  value,
  display,
  onSave,
  ...base
}: BaseProps & {
  value: string | null;
  /** How the date reads when it is not being edited. */
  display: string | null;
  onSave: (next: string | null) => Promise<void>;
}) {
  const dateOrder = useDateOrder();
  const { disabled, onError } = use(EditingContext);
  const [editing, setEditing] = useState(false);
  // What the calendar shows while open: a typed date, or the month being browsed. Only picking a
  // day, or pressing Enter on a typed date, saves.
  const [draft, setDraft] = useState(value);

  // Escape puts the calendar away; it is heard before the page's own Escape, which would close the panel.
  useEffect(() => {
    if (!editing) return;
    const close = (event: globalThis.KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.stopPropagation();
      setEditing(false);
    };
    document.addEventListener("keydown", close, true);
    return () => document.removeEventListener("keydown", close, true);
  }, [editing]);

  return (
    <EditableProperty
      base={base}
      onEdit={
        disabled
          ? undefined
          : () => {
              setDraft(value);
              setEditing(true);
            }
      }
      editing={editing}
      editor={
        <DatePickerCalendar
          dateFormat={dateOrder}
          weekStartsOn={1}
          value={draft}
          onChange={setDraft}
          onSelect={(next) => {
            setEditing(false);
            if (next !== value) onSave(next).catch(onError);
          }}
          onClear={() => {
            setEditing(false);
            if (value !== null) onSave(null).catch(onError);
          }}
        />
      }
    >
      {display}
    </EditableProperty>
  );
}
