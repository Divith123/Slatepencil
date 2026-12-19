"use client";

import { useState } from "react";

import { DEFAULT_TOAST_LIMIT } from "./constants/DefaultToastLimit";
import { ToastContext } from "./contexts/ToastContext";
import { createToastStore } from "./stores/createToastStore";
import { type ToastProviderProps } from "../types/ToastProviderProps";

export const ToastProvider = ({ children, limit = DEFAULT_TOAST_LIMIT }: ToastProviderProps) => {
  const [store] = useState(() => createToastStore(limit));

  return <ToastContext value={store}>{children}</ToastContext>;
};
