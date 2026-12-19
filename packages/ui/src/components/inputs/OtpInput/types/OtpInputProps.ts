export type OtpInputProps = {
  /** The code, one character per cell. */
  value: string;
  onValueChange?: (value: string) => void;
  /** Number of cells. */
  length?: number;
  disabled?: boolean;
  /** Marks the whole code as rejected, for example by the server. */
  invalid?: boolean;
  autoFocus?: boolean;
  name?: string;
  id?: string;
  /** Accessible name of the group of cells. */
  "aria-label"?: string;
  className?: string;
};
