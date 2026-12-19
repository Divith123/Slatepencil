"use client";

import {
  isBoolean,
  isNonEmptyString,
  isNumber,
  isString,
} from "../../../../../utilities/guards/guards";
import { JsonArrayNode } from "./JsonArrayNode";
import { JsonObjectNode } from "./JsonObjectNode";
import { JsonValueNode } from "./JsonValueNode";
import { useJsonTreeContextOrThrow } from "../hooks/useJsonTreeContextOrThrow";
import { isArray } from "../utils/isArray";
import { IconCheckbox, IconCircleOff, IconNumber9, IconTypography } from "../../../../../icons";
import { isDefined } from "../../../../../utilities/guards/isDefined";
import { type JsonValue } from "../../../../../utilities/types/json";

export const JsonNode = ({
  label,
  value,
  depth,
  keyPath,
}: {
  label?: string;
  value: JsonValue;
  depth: number;
  keyPath: string;
}) => {
  const { getNodeHighlighting, emptyStringLabel } = useJsonTreeContextOrThrow();

  const highlighting = getNodeHighlighting?.(keyPath);

  if (!isDefined(value)) {
    return (
      <JsonValueNode
        label={label}
        valueAsString="null"
        Icon={IconCircleOff}
        highlighting={highlighting}
      />
    );
  }

  if (isString(value)) {
    return (
      <JsonValueNode
        label={label}
        valueAsString={isNonEmptyString(value) ? value : emptyStringLabel}
        Icon={IconTypography}
        highlighting={highlighting}
      />
    );
  }

  if (isNumber(value)) {
    return (
      <JsonValueNode
        label={label}
        valueAsString={String(value)}
        Icon={IconNumber9}
        highlighting={highlighting}
      />
    );
  }

  if (isBoolean(value)) {
    return (
      <JsonValueNode
        label={label}
        valueAsString={String(value)}
        Icon={IconCheckbox}
        highlighting={highlighting}
      />
    );
  }

  if (isArray(value)) {
    return (
      <JsonArrayNode
        label={label}
        value={value}
        depth={depth}
        keyPath={keyPath}
        highlighting={highlighting}
      />
    );
  }

  return (
    <JsonObjectNode
      label={label}
      value={value}
      depth={depth}
      keyPath={keyPath}
      highlighting={highlighting}
    />
  );
};
