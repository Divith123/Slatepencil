/**
 * Type guards the library needs. First-party so the package carries no
 * runtime utility dependency beyond its UI primitives.
 */

export const isString = (value: unknown): value is string => typeof value === "string";

export const isNumber = (value: unknown): value is number => typeof value === "number";

export const isBoolean = (value: unknown): value is boolean => typeof value === "boolean";

export const isFunction = (value: unknown): value is (...args: never[]) => unknown =>
  typeof value === "function";

export const isUndefined = (value: unknown): value is undefined => value === undefined;

export const isNull = (value: unknown): value is null => value === null;

export const isArray = (value: unknown): value is unknown[] => Array.isArray(value);

export const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

export const isNonEmptyString = (value: unknown): value is string =>
  isString(value) && value.length > 0;

export const isNonEmptyArray = (value: unknown): value is [unknown, ...unknown[]] =>
  isArray(value) && value.length > 0;

export const isPositiveInteger = (value: unknown): value is number =>
  isNumber(value) && Number.isInteger(value) && value > 0;
