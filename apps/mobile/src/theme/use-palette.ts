import { useColorScheme } from "react-native";

import { darkPalette, lightPalette, type Palette } from "./palette";

export function usePalette(): Palette {
  return useColorScheme() === "dark" ? darkPalette : lightPalette;
}
