"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderIndicatorProps } from "../types/SliderIndicatorProps";

const styles = sliderRecipe();

export const SliderIndicator = ({ className, ...props }: SliderIndicatorProps) => (
  <SliderPrimitive.Indicator {...props} className={mergeClassNames(styles.indicator, className)} />
);
