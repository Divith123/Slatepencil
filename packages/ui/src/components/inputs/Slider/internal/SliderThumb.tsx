"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderThumbProps } from "../types/SliderThumbProps";

const styles = sliderRecipe();

export const SliderThumb = ({ className, ...props }: SliderThumbProps) => (
  <SliderPrimitive.Thumb {...props} className={mergeClassNames(styles.thumb, className)} />
);
