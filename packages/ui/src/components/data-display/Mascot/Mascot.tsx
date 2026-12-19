"use client";

import { clsx } from "clsx";
import { Mascot as PageMascot } from "page-mascot";

import { mascotRecipe } from "./Mascot.classes";
import { CAST } from "./internal/cast";
import { type MascotProps } from "./types/MascotProps";

const styles = mascotRecipe();

export const Mascot = ({ name, size = 160, label, className }: MascotProps) => {
  const character = CAST[name];
  return (
    <PageMascot
      directions={character.directions}
      reactions={character.reactions}
      size={size}
      label={label ?? character.label}
      className={clsx(styles.root, className)}
    />
  );
};
