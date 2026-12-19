import { type ThemeColor } from "../../../../theme";

export type JsonNodeHighlighting = Extract<ThemeColor, "pink" | "red"> | "partial-pink";
