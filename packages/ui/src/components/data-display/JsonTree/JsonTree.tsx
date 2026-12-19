"use client";

import { IconBrackets } from "../../../icons";
import { isDefined } from "../../../utilities/guards/isDefined";
import { JsonList } from "./internal/parts/JsonList";
import { JsonNestedNode } from "./internal/nodes/JsonNestedNode";
import { JsonNode } from "./internal/nodes/JsonNode";
import { JsonTreeContextProvider } from "./internal/JsonTreeContextProvider";
import { isTwoFirstDepths } from "./internal/utils/isTwoFirstDepths";
import { type JsonTreeProps } from "./types/JsonTreeProps";

export const JsonTree = ({
  value,
  entries,
  shouldExpandNodeInitially = isTwoFirstDepths,
  ...context
}: JsonTreeProps) => (
  <JsonTreeContextProvider value={{ ...context, shouldExpandNodeInitially }}>
    <JsonList depth={0}>
      {isDefined(entries) ? (
        <JsonNestedNode
          elements={entries}
          Icon={IconBrackets}
          depth={0}
          keyPath=""
          emptyElementsText={context.emptyObjectLabel}
        />
      ) : (
        <JsonNode value={value ?? null} depth={0} keyPath="" />
      )}
    </JsonList>
  </JsonTreeContextProvider>
);
