"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderControlProps } from "../types/SliderControlProps";

const styles = sliderRecipe();

export const SliderControl = ({ className, ...props }: SliderControlProps) => (
  <SliderPrimitive.Control {...props} className={mergeClassNames(styles.control, className)} />
);
