import { type useRender } from "@base-ui/react/use-render";

export type ImageInputProps = Omit<useRender.ComponentProps<"div">, "children" | "onAbort"> & {
  src?: string | null;
  onUpload?: (file: File, signal?: AbortSignal) => void | Promise<void>;
  onRemove?: () => void;
  onAbort?: () => void;
  disabled?: boolean;
  isUploading?: boolean;
  helperText?: string;
  errorMessage?: string | null;
  uploadLabel?: string;
  removeLabel?: string;
  abortLabel?: string;
  accept?: string;
  maxFileSize?: number;
};
