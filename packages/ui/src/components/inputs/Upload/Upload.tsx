"use client";

import { useFileUpload } from "../../../utilities/files/useFileUpload";
import { Text } from "../../typography/Text/Text";

import { isNonEmptyString } from "../../../utilities/guards/guards";
import { clsx } from "clsx";
import { type ChangeEvent, type DragEvent, useRef } from "react";

import { IconUpload, IconX } from "../../../icons";
import { isDefined } from "../../../utilities/guards/isDefined";

import { uploadRecipe } from "./Upload.classes";
import { type UploadProps } from "./types/UploadProps";

const styles = uploadRecipe();

export const Upload = ({
  accept,
  maxFileSize,
  id,
  onFile,
  previewUrl,
  onRemove,
  disabled = false,
  className,
  "aria-label": ariaLabel,
  children,
}: UploadProps) => {
  const upload = useFileUpload({ accept: accept ?? "image/*", maxFileSize, disabled, onFile });
  const fileInputRef = useRef<HTMLInputElement>(null);
  const hasPreview = isNonEmptyString(previewUrl);
  const isSelectionUnavailable = disabled || upload.busy || !isDefined(onFile);

  const openFilePicker = () => {
    if (isSelectionUnavailable) {
      return;
    }

    fileInputRef.current?.click();
  };

  const handleFileChange = (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.currentTarget.files?.[0];

    event.currentTarget.value = "";

    if (isSelectionUnavailable || !isDefined(file)) {
      return;
    }

    upload.select(file);
  };

  const handleDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();

    if (isSelectionUnavailable) {
      return;
    }

    upload.select(event.dataTransfer.files[0]);
  };

  return (
    <>
      <div
        data-tour="file"
        className={clsx(styles.root, className)}
        data-disabled={disabled || upload.busy || undefined}
        aria-busy={upload.busy || undefined}
        onDragOver={(event) => event.preventDefault()}
        onDrop={handleDrop}
      >
        <input
          ref={fileInputRef}
          id={id}
          className={styles.fileInput}
          type="file"
          accept={accept}
          disabled={isSelectionUnavailable}
          onChange={handleFileChange}
          hidden
        />
        {hasPreview ? (
          <>
            <button
              type="button"
              className={styles.tile}
              disabled={isSelectionUnavailable}
              aria-label={ariaLabel ? `Replace ${ariaLabel.toLowerCase()}` : "Replace image"}
              onClick={openFilePicker}
            >
              <img className={styles.preview} src={previewUrl} alt="" />
            </button>
            {isDefined(onRemove) && (
              <button
                type="button"
                className={styles.removeButton}
                aria-label="Remove image"
                disabled={disabled || upload.busy}
                onClick={onRemove}
              >
                <IconX aria-hidden />
              </button>
            )}
          </>
        ) : (
          <button
            type="button"
            className={styles.tile}
            disabled={isSelectionUnavailable}
            aria-label={ariaLabel}
            onClick={openFilePicker}
          >
            {children ?? (
              <>
                <IconUpload className={styles.uploadIcon} aria-hidden />
                <span>Add image</span>
              </>
            )}
          </button>
        )}
      </div>
      {upload.error ? (
        <Text color="danger" role="alert">
          {upload.error}
        </Text>
      ) : null}
    </>
  );
};
