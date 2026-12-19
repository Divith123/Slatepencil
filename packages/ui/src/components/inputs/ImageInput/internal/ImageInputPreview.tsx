"use client";

import { isNonEmptyString } from "../../../../utilities/guards/guards";
import { useState } from "react";

import { IconPhotoUp } from "../../../../icons";
import { useTheme } from "../../../../theme";

import { imageInputRecipe } from "../ImageInput.classes";

const styles = imageInputRecipe();

type ImageInputPreviewProps = {
  src?: string | null;
};

export const ImageInputPreview = ({ src }: ImageInputPreviewProps) => {
  const theme = useTheme();
  const [hasError, setHasError] = useState(false);

  if (!isNonEmptyString(src) || hasError) {
    return <IconPhotoUp size={theme.icon.size.lg} aria-hidden />;
  }

  return <img className={styles.image} src={src} alt="" onError={() => setHasError(true)} />;
};
