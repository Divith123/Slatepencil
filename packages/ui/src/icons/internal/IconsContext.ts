import { createContext } from "react";

import { type IconComponent } from "../types/IconComponent";

export const IconsContext = createContext<Record<string, IconComponent>>({});
