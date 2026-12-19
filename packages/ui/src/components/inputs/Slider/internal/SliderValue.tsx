"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderValueProps } from "../types/SliderValueProps";

const styles = sliderRecipe();

export const SliderValue = ({ className, ...props }: SliderValueProps) => (
  <SliderPrimitive.Value {...props} className={mergeClassNames(styles.value, className)} />
);
