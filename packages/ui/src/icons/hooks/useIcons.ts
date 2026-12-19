import { use } from "react";

import { Icon123 } from "../generated/Icons";
import { IconsContext } from "../internal/IconsContext";

export const useIcons = () => {
  const icons = use(IconsContext);
  const defaultIcon = Icon123;

  const getIcons = () => {
    return icons;
  };

  const getIcon = (iconKey?: string | null, customDefaultIcon?: string) => {
    return icons[iconKey ?? ""] || icons[customDefaultIcon ?? ""] || defaultIcon;
  };

  return { getIcons, getIcon };
};
