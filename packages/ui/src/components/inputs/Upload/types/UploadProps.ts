import { type ReactNode } from "react";

export type UploadProps = {
  /** Value of the file input's accept attribute, e.g. "image/png,image/jpeg". */
  accept?: string;
  maxFileSize?: number;
  id?: string;
  onFile?: (file: File, signal?: AbortSignal) => void | Promise<void>;
  /** Image shown instead of the empty tile. */
  previewUrl?: string | null;
  onRemove?: () => void;
  disabled?: boolean;
  className?: string;
  /** Accessible name of the tile that opens the file picker. */
  "aria-label"?: string;
  /** Content of the empty tile. */
  children?: ReactNode;
};
