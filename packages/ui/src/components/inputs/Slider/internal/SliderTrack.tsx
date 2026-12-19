"use client";

import { Slider as SliderPrimitive } from "@base-ui/react/slider";

import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { sliderRecipe } from "../Slider.classes";
import { type SliderTrackProps } from "../types/SliderTrackProps";

const styles = sliderRecipe();

export const SliderTrack = ({ className, ...props }: SliderTrackProps) => (
  <SliderPrimitive.Track {...props} className={mergeClassNames(styles.track, className)} />
);
