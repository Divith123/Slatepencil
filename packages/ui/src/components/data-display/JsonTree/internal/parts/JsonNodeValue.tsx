"use client";

import { useJsonTreeContextOrThrow } from "../hooks/useJsonTreeContextOrThrow";
import { type JsonNodeHighlighting } from "../../types/JsonNodeHighlighting";
import { isDefined } from "../../../../../utilities/guards/isDefined";
import { clsx } from "clsx";

import { jsonNodeValueRecipe } from "./JsonNodeValue.classes";

const styles = jsonNodeValueRecipe();

export const JsonNodeValue = ({
  valueAsString,
  highlighting,
}: {
  valueAsString: string;
  highlighting?: JsonNodeHighlighting | undefined;
}) => {
  const { onNodeValueClick } = useJsonTreeContextOrThrow();

  const isInteractive = isDefined(onNodeValueClick);

  const handleClick = () => {
    onNodeValueClick?.(valueAsString);
  };

  const valueClassName = clsx(
    styles.text,
    highlighting === "pink" && styles.pink,
    highlighting === "red" && styles.red,
  );

  if (isInteractive) {
    return (
      <button className={clsx(valueClassName, styles.button)} type="button" onClick={handleClick}>
        {valueAsString}
      </button>
    );
  }

  return <span className={valueClassName}>{valueAsString}</span>;
};
