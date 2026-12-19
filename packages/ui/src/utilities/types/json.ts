/** JSON-shaped values, local so the package needs no type utility dependency. */
export type JsonValue = string | number | boolean | null | JsonObject | JsonArray;

export type JsonObject = { [Key in string]: JsonValue };

export type JsonArray = JsonValue[];
