"use client";

import { JsonNodeLabel } from "../parts/JsonNodeLabel";
import { JsonNodeValue } from "../parts/JsonNodeValue";
import { type JsonNodeHighlighting } from "../../types/JsonNodeHighlighting";
import { type IconComponent } from "../../../../../icons";

import { jsonValueNodeRecipe } from "./JsonValueNode.classes";

const styles = jsonValueNodeRecipe();

type JsonValueNodeProps = {
  valueAsString: string;
  highlighting: JsonNodeHighlighting | undefined;
} & (
  | {
      label: string;
      Icon: IconComponent;
    }
  | {
      label?: never;
      Icon?: unknown;
    }
);

export const JsonValueNode = (props: JsonValueNodeProps) => {
  return (
    <li className={styles.listItem}>
      {props.label && (
        <JsonNodeLabel label={props.label} Icon={props.Icon} highlighting={props.highlighting} />
      )}

      <JsonNodeValue valueAsString={props.valueAsString} highlighting={props.highlighting} />
    </li>
  );
};
