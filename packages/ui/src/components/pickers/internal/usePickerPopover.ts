import { useState, type KeyboardEvent } from "react";

/**
 * The popover of a read-only picker field: whether it is open, the value being chosen in it, and
 * committing that value. The draft restarts from the field's value each time the popover opens,
 * so a choice abandoned by closing it never reaches the field.
 */
export function usePickerPopover<V>(
  value: V | null,
  disabled: boolean,
  onChange: ((value: V | null) => void) | undefined,
) {
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState<V | null>(value);

  function handleOpenChange(next: boolean): void {
    if (next) setDraft(value);
    setOpen(next);
  }

  function handleTriggerKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      if (!disabled) handleOpenChange(!open);
    }
  }

  function commit(next: V | null): void {
    onChange?.(next);
    setOpen(false);
  }

  return { open, draft, setDraft, handleOpenChange, handleTriggerKeyDown, commit };
}
