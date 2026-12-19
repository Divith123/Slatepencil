import React from "react";

import { getThemeScopeContext } from "../internal/getThemeScopeContext";

export const useThemeContainer = (): HTMLElement | null => React.use(getThemeScopeContext());
