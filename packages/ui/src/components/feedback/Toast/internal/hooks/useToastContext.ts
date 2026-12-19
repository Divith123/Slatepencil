import { use } from "react";

import { isDefined } from "../../../../../utilities/guards/isDefined";

import { ToastContext } from "../contexts/ToastContext";

export const useToastContext = () => {
  const context = use(ToastContext);

  if (!isDefined(context)) {
    throw new Error("Toast components must be used within a ToastProvider.");
  }

  return context;
};
