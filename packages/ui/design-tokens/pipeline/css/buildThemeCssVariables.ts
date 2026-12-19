import { type CollectedTokenLeaf } from "../../types/CollectedTokenLeaf";
import { buildLeafTree } from "../tree/buildLeafTree";
import { GENERATED_TYPESCRIPT_HEADER } from "../typescript/generatedTypeScriptHeader";
import { quoteSingle } from "../typescript/quoteSingle";
import { serializeTree } from "../typescript/serializeTree";

export const buildThemeCssVariables = (leaves: CollectedTokenLeaf[]): string => {
  const tree = buildLeafTree({
    leaves,
    leafValue: (leaf) => quoteSingle(`var(${leaf.varName})`),
  });
  return `${GENERATED_TYPESCRIPT_HEADER}
export const themeCssVariables = ${serializeTree({ node: tree, separator: "," })};
`;
};
