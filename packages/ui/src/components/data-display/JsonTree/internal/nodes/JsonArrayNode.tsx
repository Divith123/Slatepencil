"use client";

import { JsonNestedNode } from "./JsonNestedNode";
import { useJsonTreeContextOrThrow } from "../hooks/useJsonTreeContextOrThrow";
import { type JsonNodeHighlighting } from "../../types/JsonNodeHighlighting";
import { IconBrackets } from "../../../../../icons";
import { type JsonArray } from "../../../../../utilities/types/json";

export const JsonArrayNode = ({
  label,
  value,
  depth,
  keyPath,
  highlighting,
}: {
  label?: string;
  value: JsonArray;
  depth: number;
  keyPath: string;
  highlighting: JsonNodeHighlighting | undefined;
}) => {
  const { emptyArrayLabel } = useJsonTreeContextOrThrow();

  return (
    <JsonNestedNode
      elements={[...value.entries()].map(([index, item]) => ({
        id: index,
        label: String(index),
        value: item,
      }))}
      renderElementsCount={(count) => `[${count}]`}
      label={label}
      Icon={IconBrackets}
      depth={depth}
      emptyElementsText={emptyArrayLabel}
      keyPath={keyPath}
      highlighting={highlighting}
    />
  );
};
