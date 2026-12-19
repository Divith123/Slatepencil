"use client";

import { clsx } from "clsx";
import { type CSSProperties } from "react";

import { themeCssVariables } from "../../../theme";
import { isDefined } from "../../../utilities/guards/isDefined";

import { type LoaderProps } from "./types/LoaderProps";

import { loaderRecipe } from "./Loader.classes";

const styles = loaderRecipe();

export const Loader = ({ color, className, style, ref, ...props }: LoaderProps) => (
  <div
    {...props}
    ref={ref}
    className={clsx(styles.root, className)}
    style={
      {
        ...(isDefined(color) && {
          "--loader-color": themeCssVariables.tag.text[color],
          color: "var(--loader-color)",
        }),
        ...style,
      } as CSSProperties
    }
    aria-hidden="true"
  >
    <span className={styles.dot} />
    <span className={styles.dot} />
    <span className={styles.dot} />
  </div>
);
