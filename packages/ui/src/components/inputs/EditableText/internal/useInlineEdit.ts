"use client";

import { useState, type KeyboardEvent } from "react";

import { type EditableTextProps } from "../types/EditableTextProps";

export type InlineEditOptions = Omit<EditableTextProps, "label" | "children">;

/**
 * The behaviour of text that is edited in place: pressing it starts, Enter or leaving the box
 * saves, Escape puts the old text back. It leaves the look to the caller; render the input as an
 * `InlineInput`, which takes the cursor when it appears.
 */
export function useInlineEdit({
  value,
  initialMode = "reading",
  disabled = false,
  whenEmpty = "restore",
  onSave,
  onError,
  onFinish,
}: InlineEditOptions) {
  const [editing, setEditing] = useState(initialMode === "editing" && !disabled);
  const [draft, setDraft] = useState(value);
  function start() {
    if (disabled) return;
    setDraft(value);
    setEditing(true);
  }

  async function commit() {
    const next = draft.trim();
    setEditing(false);
    if (next === value.trim() || (next === "" && whenEmpty === "restore")) {
      setDraft(value);
      onFinish?.();
      return;
    }
    try {
      await onSave(next);
    } catch (failure) {
      setDraft(value);
      onError?.(failure);
    } finally {
      onFinish?.();
    }
  }

  function handleKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") {
      event.preventDefault();
      void commit();
    } else if (event.key === "Escape") {
      // Leaving the box must not also close whatever holds it, such as a side panel.
      event.stopPropagation();
      setDraft(value);
      setEditing(false);
      onFinish?.();
    }
  }

  return { editing, draft, setDraft, start, commit, handleKeyDown };
}
