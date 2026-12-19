import type { ReactNode } from "react";

export type EntranceProps = {
  trigger?: string | number | boolean | null;
  className?: string;
  children: ReactNode;
};
