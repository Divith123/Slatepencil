"use client";

import { useFileUpload } from "../../../utilities/files/useFileUpload";
import { Text } from "../../typography/Text/Text";

import { clsx } from "clsx";
import { useRef, useState, type ChangeEvent, type DragEvent } from "react";

import { fileDropzoneRecipe } from "./FileDropzone.classes";
import { type FileDropzoneProps } from "./types/FileDropzoneProps";

const styles = fileDropzoneRecipe();

export const FileDropzone = ({
  accept,
  onFile,
  maxFileSize,
  disabled = false,
  "aria-label": ariaLabel,
  children,
  className,
}: FileDropzoneProps) => {
  const upload = useFileUpload({ accept, disabled, maxFileSize, onFile });
  const inputRef = useRef<HTMLInputElement>(null);
  const [dragging, setDragging] = useState(false);

  function handleDrop(event: DragEvent<HTMLLabelElement>) {
    event.preventDefault();
    setDragging(false);
    if (disabled) return;
    upload.select(event.dataTransfer.files[0]);
  }

  function handleChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    upload.select(file);
    // The same file can then be chosen again after the person fixes it.
    event.target.value = "";
  }

  return (
    <label
      data-tour="file"
      className={clsx(styles.root, className)}
      data-dragging={dragging || undefined}
      data-disabled={disabled || upload.busy || undefined}
      aria-busy={upload.busy || undefined}
      onDragEnter={(event) => {
        event.preventDefault();
        if (!disabled) setDragging(true);
      }}
      onDragOver={(event) => event.preventDefault()}
      onDragLeave={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setDragging(false);
      }}
      onDrop={handleDrop}
    >
      <input
        ref={inputRef}
        type="file"
        className={styles.input}
        accept={accept}
        disabled={disabled || upload.busy}
        aria-label={ariaLabel}
        onChange={handleChange}
      />
      {children}
      {upload.error ? (
        <Text color="danger" role="alert">
          {upload.error}
        </Text>
      ) : null}
    </label>
  );
};
