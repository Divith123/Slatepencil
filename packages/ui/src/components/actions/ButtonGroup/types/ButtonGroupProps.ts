import { type useRender } from "@base-ui/react/use-render";
import { type ButtonProps } from "../../Button/types/ButtonProps";

export type ButtonGroupProps = useRender.ComponentProps<"div"> &
  Pick<ButtonProps, "variant" | "size" | "color"> & {
    /** `attached` joins the buttons into one bar; `separate` keeps a gap between them. */
    join?: "attached" | "separate";
    /** `outline` draws a frame around the whole group. */
    frame?: "none" | "outline";
  };
