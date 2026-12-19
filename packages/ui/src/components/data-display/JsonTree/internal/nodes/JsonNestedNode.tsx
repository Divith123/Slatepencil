"use client";

import { Collapsible } from "@base-ui/react/collapsible";
import { isNonEmptyString } from "../../../../../utilities/guards/guards";
import { isDefined } from "../../../../../utilities/guards/isDefined";
import { clsx } from "clsx";
import { useState } from "react";
import { type JsonValue } from "../../../../../utilities/types/json";

import { JsonArrow } from "../parts/JsonArrow";
import { JsonNode } from "./JsonNode";
import { JsonNodeLabel } from "../parts/JsonNodeLabel";
import { JsonValueNode } from "./JsonValueNode";
import { useJsonTreeContextOrThrow } from "../hooks/useJsonTreeContextOrThrow";
import { type JsonNodeHighlighting } from "../../types/JsonNodeHighlighting";
import { type IconComponent } from "../../../../../icons";

import { jsonNestedNodeRecipe } from "./JsonNestedNode.classes";

const styles = jsonNestedNodeRecipe();

export const JsonNestedNode = ({
  label,
  Icon,
  elements,
  renderElementsCount,
  emptyElementsText,
  depth,
  keyPath,
  highlighting,
}: {
  label?: string;
  Icon: IconComponent;
  elements: Array<{ id: string | number; label: string; value: JsonValue }>;
  renderElementsCount?: (count: number) => string;
  emptyElementsText: string;
  depth: number;
  keyPath: string;
  highlighting?: JsonNodeHighlighting | undefined;
}) => {
  const { shouldExpandNodeInitially } = useJsonTreeContextOrThrow();

  const hideRoot = !isDefined(label);

  const [isOpen, setIsOpen] = useState(shouldExpandNodeInitially({ keyPath, depth }));

  const renderedChildren = (
    <ul className={clsx(styles.list, depth > 0 && styles.nested)}>
      {elements.length === 0 ? (
        <JsonValueNode valueAsString={emptyElementsText} highlighting={undefined} />
      ) : (
        elements.map(({ id, label: elementLabel, value }) => {
          const nextKeyPath = isNonEmptyString(keyPath) ? `${keyPath}.${id}` : String(id);

          return (
            <JsonNode
              key={id}
              label={elementLabel}
              value={value}
              depth={depth + 1}
              keyPath={nextKeyPath}
            />
          );
        })
      )}
    </ul>
  );

  const handleArrowClick = () => {
    setIsOpen(!isOpen);
  };

  if (hideRoot) {
    return <li className={styles.container}>{renderedChildren}</li>;
  }

  return (
    <Collapsible.Root className={styles.container} open={isOpen} render={<li />}>
      <div className={styles.labelContainer}>
        <JsonArrow
          isOpen={isOpen}
          onClick={handleArrowClick}
          variant={
            highlighting === "partial-pink"
              ? "pink"
              : highlighting === "red"
                ? highlighting
                : undefined
          }
        />

        <JsonNodeLabel
          label={label}
          Icon={Icon}
          highlighting={highlighting === "red" ? highlighting : undefined}
        />

        {renderElementsCount && (
          <span
            className={clsx(
              styles.elementsCount,
              highlighting === "red" && styles.elementsCountRed,
            )}
          >
            {renderElementsCount(elements.length)}
          </span>
        )}
      </div>

      <Collapsible.Panel className={styles.panel}>{renderedChildren}</Collapsible.Panel>
    </Collapsible.Root>
  );
};
