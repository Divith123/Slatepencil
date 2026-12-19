"use client";

import { InlineInput } from "./internal/InlineInput";

import { editableTextRecipe } from "./EditableText.classes";
import { type EditableTextProps } from "./types/EditableTextProps";
import { useInlineEdit } from "./internal/useInlineEdit";

const styles = editableTextRecipe();

/**
 * A line of text that turns into an input when pressed. Enter or leaving the box saves, Escape
 * puts the old text back.
 */
export const EditableText = ({
  label,
  disabled = false,
  children,
  ...options
}: EditableTextProps) => {
  const edit = useInlineEdit({ ...options, disabled });

  if (edit.editing) {
    return (
      <InlineInput
        aria-label={label}
        value={edit.draft}
        onValueChange={edit.setDraft}
        onBlur={() => void edit.commit()}
        onKeyDown={edit.handleKeyDown}
      />
    );
  }

  return (
    <button
      type="button"
      className={styles.display}
      aria-label={disabled ? undefined : `Edit ${label.toLowerCase()}`}
      disabled={disabled}
      onClick={edit.start}
    >
      {children}
    </button>
  );
};
