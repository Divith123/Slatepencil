import { readAsDataUrl } from "@repo/ui/utilities";

import { useState } from "react";

import { ImageCropDialog } from "@/routes/_components/dialogs/image-crop-dialog.lazy";
import { Field, Tag, Text, Upload } from "@repo/ui";

const MAX_BYTES = 10 * 1024 * 1024;
// SVGs are stored raw in the workspace payload, so they need a much tighter
// cap than raster files, which the crop step re-encodes to a bounded size.
const MAX_SVG_BYTES = 100 * 1024;
const ACCEPTED = ["image/png", "image/jpeg", "image/webp", "image/svg+xml"];

// The certificate header is a landscape asset; match standard card height
// (80px) with a proportional landscape width so cards stay aligned in a row.
const WIDE_CLASS =
  "slatepencil-h_80px! slatepencil-min-h_80px! slatepencil-w_100%! slatepencil-max-w_240px";

interface LogoUploaderProps {
  id: string;
  label: string;
  value: string | null;
  onChange: (value: string | null) => void;
  hint?: string;
  spec?: string;
  inheritance?: string;
  error?: string | null;
  /** The shape of the logo: `wide` for a banner-shaped one. */
  shape?: "square" | "wide";
}

export function LogoUploader({
  id,
  label,
  value,
  onChange,
  hint,
  spec,
  inheritance,
  error,
  shape = "square",
}: LogoUploaderProps) {
  const [localError, setLocalError] = useState<string | null>(null);
  const [cropSource, setCropSource] = useState<string | null>(null);
  const message = error ?? localError;

  async function processFile(file: File, signal?: AbortSignal): Promise<void> {
    if (!ACCEPTED.includes(file.type)) {
      setLocalError("Use a PNG, JPEG, WebP or SVG image.");
      return;
    }
    if (file.type === "image/svg+xml" && file.size > MAX_SVG_BYTES) {
      setLocalError("SVG files must be under 100KB. Export a PNG for larger artwork.");
      return;
    }

    setLocalError(null);
    try {
      const result = await readAsDataUrl(file, signal);
      if (signal?.aborted) return;
      if (file.type === "image/svg+xml") onChange(result);
      else setCropSource(result);
    } catch (failure) {
      if (signal?.aborted) return;
      setLocalError(
        failure instanceof Error
          ? failure.message
          : "That file could not be read. Try another one.",
      );
    }
  }

  return (
    <>
      <Field.Root
        className={
          "slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-flex-d_column"
        }
        data-field={id}
      >
        <Field.Label htmlFor={id}>{label}</Field.Label>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1.5"}>
          <Upload
            id={id}
            accept={ACCEPTED.join(",")}
            maxFileSize={MAX_BYTES}
            onFile={processFile}
            previewUrl={value}
            onRemove={() => onChange(null)}
            aria-label={label}
            className={shape === "wide" ? WIDE_CLASS : undefined}
          />

          {inheritance && !value ? <Tag color="gray">{inheritance}</Tag> : null}

          {hint ? (
            <Text size="sm" color="secondary" render={<span />}>
              {hint}
            </Text>
          ) : null}

          {spec ? (
            <Text size="sm" color="secondary" render={<span />}>
              {spec}
            </Text>
          ) : null}

          {message ? (
            <Text size="sm" color="danger" render={<span />}>
              {message}
            </Text>
          ) : null}
        </div>
      </Field.Root>

      {cropSource ? (
        <ImageCropDialog
          src={cropSource}
          shape={shape}
          subject="your logo"
          onApply={(dataUrl) => {
            onChange(dataUrl);
            setCropSource(null);
          }}
          onCancel={() => setCropSource(null)}
        />
      ) : null}
    </>
  );
}
