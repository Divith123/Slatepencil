import { type JsonValue } from "../../../../utilities/types/json";

export type JsonTreeEntry = {
  id: string | number;
  label: string;
  value: JsonValue;
};
