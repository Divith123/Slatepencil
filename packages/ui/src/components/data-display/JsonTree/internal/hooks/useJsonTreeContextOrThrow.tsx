"use client";

import { JsonTreeContext } from "../contexts/JsonTreeContext";
import { isDefined } from "../../../../../utilities/guards/isDefined";
import { use } from "react";

export const useJsonTreeContextOrThrow = () => {
  const value = use(JsonTreeContext);

  if (!isDefined(value)) {
    throw new Error("useJsonTreeContextOrThrow must be used within a JsonTreeContextProvider");
  }

  return value;
};
