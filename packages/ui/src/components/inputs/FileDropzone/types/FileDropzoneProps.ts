import { type ReactNode } from "react";

export type FileDropzoneProps = {
  /** File types the picker offers and the zone accepts, as for `<input accept>`: ".csv,.xlsx". */
  accept?: string;
  maxFileSize?: number;
  /** Called with the file the person drops or chooses. */
  onFile: (file: File, signal?: AbortSignal) => void | Promise<void>;
  disabled?: boolean;
  /** Names the zone for assistive technology, for example "Spreadsheet of contacts". */
  "aria-label": string;
  /** What the zone says: an icon, an instruction, the accepted formats. */
  children: ReactNode;
  className?: string;
};
