"use client";

import { useLayoutEffect } from "react";

import { useToastContext } from "../../Toast/internal/hooks/useToastContext";
import { isToastVisible } from "../../Toast/internal/utils/isToastVisible";

export const ToasterLifecycleEffect = () => {
  const store = useToastContext();

  useLayoutEffect(() => {
    store.set("mountedToasterCount", store.state.mountedToasterCount + 1);

    return () => {
      store.set("mountedToasterCount", store.state.mountedToasterCount - 1);

      if (store.state.mountedToasterCount > 0) {
        return;
      }

      store.set("toasts", store.state.toasts.filter(isToastVisible));
    };
  }, [store]);

  return null;
};
