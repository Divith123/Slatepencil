"use client";

import { JsonTreeContext } from "./contexts/JsonTreeContext";
import { type JsonTreeContextType } from "./types/JsonTreeContextType";

export const JsonTreeContextProvider = ({
  value,
  children,
}: {
  value: JsonTreeContextType;
  children: React.ReactNode;
}) => {
  return <JsonTreeContext value={value}>{children}</JsonTreeContext>;
};
