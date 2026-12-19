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
import { MINT_COLOR_TOKENS } from "./palette/green/mint";
import { ORANGE_COLOR_TOKENS } from "./palette/yellow-brown/orange";
import { PINK_COLOR_TOKENS } from "./palette/red-pink/pink";
import { PLUM_COLOR_TOKENS } from "./palette/red-pink/plum";
import { PURPLE_COLOR_TOKENS } from "./palette/violet-blue/purple";
import { RED_COLOR_TOKENS } from "./palette/red-pink/red";
import { RUBY_COLOR_TOKENS } from "./palette/red-pink/ruby";
import { SKY_COLOR_TOKENS } from "./palette/violet-blue/sky";
import { TOMATO_COLOR_TOKENS } from "./palette/red-pink/tomato";
import { TURQUOISE_COLOR_TOKENS } from "./palette/violet-blue/turquoise";
import { VIOLET_COLOR_TOKENS } from "./palette/violet-blue/violet";
import { YELLOW_COLOR_TOKENS } from "./palette/yellow-brown/yellow";
import { token } from "../token";

export const MAIN_COLOR_TOKENS = {
  red: RED_COLOR_TOKENS.scale.red9,
  ruby: RUBY_COLOR_TOKENS.scale.ruby9,
  crimson: CRIMSON_COLOR_TOKENS.scale.crimson9,
  tomato: TOMATO_COLOR_TOKENS.scale.tomato9,
  orange: ORANGE_COLOR_TOKENS.scale.orange9,
  amber: AMBER_COLOR_TOKENS.scale.amber9,
  yellow: YELLOW_COLOR_TOKENS.scale.yellow9,
  lime: LIME_COLOR_TOKENS.scale.lime9,
  grass: GRASS_COLOR_TOKENS.scale.grass9,
  green: GREEN_COLOR_TOKENS.scale.green9,
  jade: JADE_COLOR_TOKENS.scale.jade9,
  mint: MINT_COLOR_TOKENS.scale.mint9,
  turquoise: TURQUOISE_COLOR_TOKENS.scale.turquoise9,
  cyan: CYAN_COLOR_TOKENS.scale.cyan9,
  sky: SKY_COLOR_TOKENS.scale.sky9,
  iris: IRIS_COLOR_TOKENS.scale.iris9,
  violet: VIOLET_COLOR_TOKENS.scale.violet9,
  purple: PURPLE_COLOR_TOKENS.scale.purple9,
  plum: PLUM_COLOR_TOKENS.scale.plum9,
  pink: PINK_COLOR_TOKENS.scale.pink9,
  bronze: BRONZE_COLOR_TOKENS.scale.bronze9,
  gold: GOLD_COLOR_TOKENS.scale.gold9,
  brown: BROWN_COLOR_TOKENS.scale.brown9,
  gray: token({
    light: GRAY_COLOR_TOKENS.scale.gray9.light,
    dark: GRAY_COLOR_TOKENS.scale.gray7.dark,
  }),
};
