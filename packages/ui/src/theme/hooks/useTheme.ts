import React from "react";

import { getThemeContext } from "../internal/getThemeContext";
import { type ThemeType } from "../generated/themeTypes";

export const useTheme = (): ThemeType => React.use(getThemeContext()).theme;
