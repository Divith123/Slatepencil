import { type ButtonProps } from "../../../actions/Button/types/ButtonProps";

export type BannerActionProps = Omit<ButtonProps, "size" | "variant" | "color">;
