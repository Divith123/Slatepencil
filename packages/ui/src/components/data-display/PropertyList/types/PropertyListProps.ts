import { type ComponentPropsWithRef, type ReactNode } from "react";

export type PropertyListRootProps = ComponentPropsWithRef<"div">;

export type PropertyProps = Omit<ComponentPropsWithRef<"div">, "children" | "onChange"> & {
  /** Icon naming the field, shown before the label. */
  icon?: ReactNode;
  label: string;
  /** Width of the label column in pixels, so the values of a list line up. */
  labelWidth?: number;
  /** The value as read. Pass `null` when the field is empty to show `placeholder`. */
  children: ReactNode;
  /** Shown in place of an empty value. */
  placeholder?: string;
  /** Makes the value a button that calls this when pressed. Leave out for a read-only field. */
  onEdit?: () => void;
  /** Swaps the display for `editor`. */
  editing?: boolean;
  /** The control shown while `editing`: an input, a select. */
  editor?: ReactNode;
};
