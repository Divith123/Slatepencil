import { AMBER_COLOR_TOKENS } from "./palette/yellow-brown/amber";
import { BRONZE_COLOR_TOKENS } from "./palette/yellow-brown/bronze";
import { BROWN_COLOR_TOKENS } from "./palette/yellow-brown/brown";
import { CRIMSON_COLOR_TOKENS } from "./palette/red-pink/crimson";
import { CYAN_COLOR_TOKENS } from "./palette/violet-blue/cyan";
import { GOLD_COLOR_TOKENS } from "./palette/yellow-brown/gold";
import { GRASS_COLOR_TOKENS } from "./palette/green/grass";
import { GRAY_COLOR_TOKENS } from "./palette/neutral/gray";
import { GREEN_COLOR_TOKENS } from "./palette/green/green";
import { IRIS_COLOR_TOKENS } from "./palette/violet-blue/iris";
import { JADE_COLOR_TOKENS } from "./palette/green/jade";
import { LIME_COLOR_TOKENS } from "./palette/green/lime";
import { MAUVE_COLOR_TOKENS } from "./palette/neutral/mauve";
import { MINT_COLOR_TOKENS } from "./palette/green/mint";
import { OLIVE_COLOR_TOKENS } from "./palette/neutral/olive";
import { ORANGE_COLOR_TOKENS } from "./palette/yellow-brown/orange";
import { PINK_COLOR_TOKENS } from "./palette/red-pink/pink";
import { PLUM_COLOR_TOKENS } from "./palette/red-pink/plum";
import { PURPLE_COLOR_TOKENS } from "./palette/violet-blue/purple";
import { RED_COLOR_TOKENS } from "./palette/red-pink/red";
import { RUBY_COLOR_TOKENS } from "./palette/red-pink/ruby";
import { SAGE_COLOR_TOKENS } from "./palette/neutral/sage";
import { SAND_COLOR_TOKENS } from "./palette/neutral/sand";
import { SKY_COLOR_TOKENS } from "./palette/violet-blue/sky";
import { SLATE_COLOR_TOKENS } from "./palette/neutral/slate";
import { TOMATO_COLOR_TOKENS } from "./palette/red-pink/tomato";
import { TURQUOISE_COLOR_TOKENS } from "./palette/violet-blue/turquoise";
import { VIOLET_COLOR_TOKENS } from "./palette/violet-blue/violet";
import { YELLOW_COLOR_TOKENS } from "./palette/yellow-brown/yellow";
import { MAIN_COLOR_TOKENS } from "./mainColors";

export const COLOR_TOKENS = {
  ...MAIN_COLOR_TOKENS,
  ...YELLOW_COLOR_TOKENS.scale,
  ...GREEN_COLOR_TOKENS.scale,
  ...TURQUOISE_COLOR_TOKENS.scale,
  ...SKY_COLOR_TOKENS.scale,
  ...PURPLE_COLOR_TOKENS.scale,
  ...PINK_COLOR_TOKENS.scale,
  ...RED_COLOR_TOKENS.scale,
  ...ORANGE_COLOR_TOKENS.scale,
  ...GRAY_COLOR_TOKENS.scale,
  ...MAUVE_COLOR_TOKENS.scale,
  ...SLATE_COLOR_TOKENS.scale,
  ...SAGE_COLOR_TOKENS.scale,
  ...OLIVE_COLOR_TOKENS.scale,
  ...SAND_COLOR_TOKENS.scale,
  ...TOMATO_COLOR_TOKENS.scale,
  ...RUBY_COLOR_TOKENS.scale,
  ...CRIMSON_COLOR_TOKENS.scale,
  ...PLUM_COLOR_TOKENS.scale,
  ...VIOLET_COLOR_TOKENS.scale,
  ...IRIS_COLOR_TOKENS.scale,
  ...CYAN_COLOR_TOKENS.scale,
  ...JADE_COLOR_TOKENS.scale,
  ...GRASS_COLOR_TOKENS.scale,
  ...MINT_COLOR_TOKENS.scale,
  ...LIME_COLOR_TOKENS.scale,
  ...BRONZE_COLOR_TOKENS.scale,
  ...GOLD_COLOR_TOKENS.scale,
  ...BROWN_COLOR_TOKENS.scale,
  ...AMBER_COLOR_TOKENS.scale,
  transparent: {
    ...GREEN_COLOR_TOKENS.transparent,
    ...TURQUOISE_COLOR_TOKENS.transparent,
    ...SKY_COLOR_TOKENS.transparent,
    ...PURPLE_COLOR_TOKENS.transparent,
    ...PINK_COLOR_TOKENS.transparent,
    ...RED_COLOR_TOKENS.transparent,
    ...ORANGE_COLOR_TOKENS.transparent,
    ...YELLOW_COLOR_TOKENS.transparent,
    ...GRAY_COLOR_TOKENS.transparent,
    ...MAUVE_COLOR_TOKENS.transparent,
    ...SLATE_COLOR_TOKENS.transparent,
    ...SAGE_COLOR_TOKENS.transparent,
    ...OLIVE_COLOR_TOKENS.transparent,
    ...SAND_COLOR_TOKENS.transparent,
    ...TOMATO_COLOR_TOKENS.transparent,
    ...RUBY_COLOR_TOKENS.transparent,
    ...CRIMSON_COLOR_TOKENS.transparent,
    ...PLUM_COLOR_TOKENS.transparent,
    ...VIOLET_COLOR_TOKENS.transparent,
    ...IRIS_COLOR_TOKENS.transparent,
    ...CYAN_COLOR_TOKENS.transparent,
    ...JADE_COLOR_TOKENS.transparent,
    ...GRASS_COLOR_TOKENS.transparent,
    ...MINT_COLOR_TOKENS.transparent,
    ...LIME_COLOR_TOKENS.transparent,
    ...BRONZE_COLOR_TOKENS.transparent,
    ...GOLD_COLOR_TOKENS.transparent,
    ...BROWN_COLOR_TOKENS.transparent,
    ...AMBER_COLOR_TOKENS.transparent,
  },
};
