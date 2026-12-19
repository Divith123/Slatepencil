"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";
import { clsx } from "clsx";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderRootProps } from "../types/SliderRootProps";

const styles = sliderRecipe();

export const SliderRoot = <TValue extends number | readonly number[]>({
  className,
  color = "accent",
  thumbAlignment = "edge",
  ...props
}: SliderRootProps<TValue>) => (
  <SliderPrimitive.Root
    {...props}
    thumbAlignment={thumbAlignment}
    className={mergeClassNames(clsx(styles.root, styles[color]), className)}
  />
);
