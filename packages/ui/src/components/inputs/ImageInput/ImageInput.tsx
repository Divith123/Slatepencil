"use client";

import { useFileUpload } from "../../../utilities/files/useFileUpload";

import { useRender } from "@base-ui/react/use-render";
import { isNonEmptyString } from "../../../utilities/guards/guards";
import { clsx } from "clsx";
import { type ChangeEvent, useId, useRef } from "react";

import { IconTrash, IconUpload, IconX } from "../../../icons";
import { Button } from "../../actions/Button/Button";
import { isDefined } from "../../../utilities/guards/isDefined";

import { imageInputRecipe } from "./ImageInput.classes";
import { ImageInputPreview } from "./internal/ImageInputPreview";
import { type ImageInputProps } from "./types/ImageInputProps";

const styles = imageInputRecipe();

export const ImageInput = ({
  src,
  onUpload,
  onRemove,
  onAbort,
  disabled = false,
  isUploading = false,
  helperText,
  errorMessage,
  uploadLabel = "Upload",
  removeLabel = "Remove",
  abortLabel = "Abort",
  accept = "image/*",
  maxFileSize,
  className,
  render,
  ref,
  ...props
}: ImageInputProps) => {
  const upload = useFileUpload({
    accept,
    maxFileSize,
    disabled: disabled || isUploading,
    onFile: onUpload,
  });
  errorMessage = errorMessage ?? upload.error;
  const fileInputRef = useRef<HTMLInputElement>(null);
  const descriptionId = useId();
  const helperTextId = `${descriptionId}-helper`;
  const errorMessageId = `${descriptionId}-error`;
  const hasPicture = isNonEmptyString(src);
  const hasHelperText = isNonEmptyString(helperText);
  const hasErrorMessage = isNonEmptyString(errorMessage);
  const isSelectionUnavailable = disabled || !isDefined(onUpload);
  const isRemovalUnavailable = disabled || !hasPicture || !isDefined(onRemove);
  const isUploadDisabled = isSelectionUnavailable || isUploading || upload.busy;
  const isRemoveDisabled = isRemovalUnavailable || isUploading || upload.busy;
  const showAbort = isUploading && isDefined(onAbort);
  const describedBy =
    [hasHelperText && helperTextId, hasErrorMessage && errorMessageId]
      .filter(isNonEmptyString)
      .join(" ") || undefined;

  const openFilePicker = () => {
    if (isUploadDisabled) {
      return;
    }

    fileInputRef.current?.click();
  };

  const handleFileChange = (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.currentTarget.files?.[0];

    event.currentTarget.value = "";

    if (isUploadDisabled || !isDefined(file)) {
      return;
    }

    upload.select(file);
  };

  return useRender({
    render,
    ref,
    props: {
      ...props,
      className: clsx(styles.root, className),
      "aria-busy": isUploading || upload.busy || props["aria-busy"],
      children: (
        <>
          <button
            className={styles.preview}
            type="button"
            disabled={isSelectionUnavailable}
            aria-disabled={isUploading || upload.busy || undefined}
            aria-label={uploadLabel}
            aria-describedby={describedBy}
            onClick={openFilePicker}
          >
            <ImageInputPreview key={src} src={src} />
          </button>
          <div className={styles.content}>
            <div className={styles.actions}>
              <input
                ref={fileInputRef}
                className={styles.fileInput}
                type="file"
                accept={accept}
                disabled={isUploadDisabled}
                hidden
                onChange={handleFileChange}
              />
              {showAbort ? (
                <Button
                  type="button"
                  startIcon={<IconX />}
                  onClick={onAbort}
                  disabled={disabled}
                  variant="outline"
                >
                  {abortLabel}
                </Button>
              ) : (
                <Button
                  type="button"
                  startIcon={<IconUpload />}
                  onClick={openFilePicker}
                  disabled={isUploadDisabled}
                  focusableWhenDisabled={isUploading && !isSelectionUnavailable}
                  aria-describedby={describedBy}
                  variant="outline"
                >
                  {uploadLabel}
                </Button>
              )}
              <Button
                type="button"
                startIcon={<IconTrash />}
                onClick={onRemove}
                disabled={isRemoveDisabled}
                focusableWhenDisabled={isUploading && !isRemovalUnavailable}
                variant="outline"
              >
                {removeLabel}
              </Button>
            </div>
            {hasHelperText && (
              <span className={styles.helperText} id={helperTextId}>
                {helperText}
              </span>
            )}
            {hasErrorMessage && (
              <span className={styles.errorMessage} id={errorMessageId} role="alert">
                {errorMessage}
              </span>
            )}
          </div>
        </>
      ),
    },
  });
};
