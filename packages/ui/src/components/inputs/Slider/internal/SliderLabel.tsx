"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderLabelProps } from "../types/SliderLabelProps";

const styles = sliderRecipe();

export const SliderLabel = ({ className, ...props }: SliderLabelProps) => (
  <SliderPrimitive.Label {...props} className={mergeClassNames(styles.label, className)} />
);
