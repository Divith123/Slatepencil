"use client";

import { type JSX, useEffect, useState } from "react";

import { IconsContext } from "../internal/IconsContext";
import { type IconComponent } from "../types/IconComponent";

type IconsProviderProps = {
  children: JSX.Element;
};

export const IconsProvider = ({ children }: IconsProviderProps) => {
  const [icons, setIcons] = useState<Record<string, IconComponent>>({});

  useEffect(() => {
    import("./internal/AllIcons").then(({ ALL_ICONS }) => {
      setIcons(ALL_ICONS);
    });
  }, []);

  return <IconsContext value={icons}>{children}</IconsContext>;
};
