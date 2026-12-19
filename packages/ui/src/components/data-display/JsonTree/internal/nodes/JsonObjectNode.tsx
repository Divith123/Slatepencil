"use client";

import { JsonNestedNode } from "./JsonNestedNode";
import { useJsonTreeContextOrThrow } from "../hooks/useJsonTreeContextOrThrow";
import { type JsonNodeHighlighting } from "../../types/JsonNodeHighlighting";
import { IconCube } from "../../../../../icons";
import { type JsonObject } from "../../../../../utilities/types/json";

export const JsonObjectNode = ({
  label,
  value,
  depth,
  keyPath,
  highlighting,
}: {
  label?: string;
  value: JsonObject;
  depth: number;
  keyPath: string;
  highlighting: JsonNodeHighlighting | undefined;
}) => {
  const { emptyObjectLabel } = useJsonTreeContextOrThrow();

  return (
    <JsonNestedNode
      elements={Object.entries(value).map(([key, entry]) => ({
        id: key,
        label: key,
        value: entry,
      }))}
      renderElementsCount={(count) => `{${count}}`}
      label={label}
      Icon={IconCube}
      depth={depth}
      emptyElementsText={emptyObjectLabel}
      keyPath={keyPath}
      highlighting={highlighting}
    />
  );
};
