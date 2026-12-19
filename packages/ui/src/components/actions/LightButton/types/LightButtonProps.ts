import { type ButtonProps } from "../../Button/types/ButtonProps";

export type LightButtonProps = ButtonProps & {
  emphasis?: "standard" | "subtle";
};
