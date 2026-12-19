"use client";

import { Button } from "../../../actions/Button/Button";
import { mergeClassNames } from "../../../../utilities/styling/mergeClassNames";

import { bannerActionRecipe } from "./BannerAction.classes";
import { type BannerActionProps } from "../types/BannerActionProps";

const styles = bannerActionRecipe();

export const BannerAction = ({ className, ...props }: BannerActionProps) => {
  return (
    <Button
      {...props}
      size="sm"
      variant="outline"
      className={mergeClassNames(styles.action, className)}
    />
  );
};
