"use client";

import { isNonEmptyString } from "../../../../../utilities/guards/guards";

import { getSafeUrl } from "../../../../../utilities/strings/getSafeUrl";
import { linkifyText } from "./linkifyText";

import { linkifiedTextRecipe } from "./LinkifiedText.classes";

type LinkifiedTextProps = {
  text: string;
};

export const LinkifiedText = ({ text }: LinkifiedTextProps) => {
  if (!isNonEmptyString(text)) {
    return null;
  }

  return (
    <>
      {linkifyText(text).map((part, index) =>
        part.type === "link" ? (
          <a
            key={index}
            className={linkifiedTextRecipe()}
            href={getSafeUrl(part.content)}
            target="_blank"
            rel="noopener noreferrer"
            onClick={(event) => event.stopPropagation()}
          >
            {part.content}
          </a>
        ) : (
          part.content
        ),
      )}
    </>
  );
};
