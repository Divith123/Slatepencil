import { type InputProps } from "../../../../inputs/Input/types/InputProps";

export type DropdownSearchProps = Omit<InputProps, "onValueChange" | "size"> & {
  onValueChange?: (value: string) => void;
};
