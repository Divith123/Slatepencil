import { type ComponentPropsWithRef, type ReactNode } from "react";

export type DetailSectionProps = Omit<ComponentPropsWithRef<"section">, "title"> & {
  title: string;
  /** How many items the section holds, shown beside the title. */
  count?: number;
  /** Control at the end of the header, usually an icon button that adds an item. */
  action?: ReactNode;
};
