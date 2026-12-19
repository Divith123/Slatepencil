import { describe, expect, test } from "vitest";

import {
  isArray,
  isBoolean,
  isFunction,
  isNonEmptyArray,
  isNonEmptyString,
  isNull,
  isNumber,
  isObject,
  isPositiveInteger,
  isString,
  isUndefined,
} from "./guards";
import { isDefined } from "./isDefined";

describe("guards", () => {
  test("primitive type guards", () => {
    expect(isString("x")).toBe(true);
    expect(isString(1)).toBe(false);
    expect(isNumber(1)).toBe(true);
    expect(isNumber(NaN)).toBe(true);
    expect(isNumber("1")).toBe(false);
    expect(isBoolean(true)).toBe(true);
    expect(isBoolean(0)).toBe(false);
    expect(isFunction(() => undefined)).toBe(true);
    expect(isFunction({})).toBe(false);
    expect(isUndefined(undefined)).toBe(true);
    expect(isUndefined(null)).toBe(false);
    expect(isNull(null)).toBe(true);
    expect(isNull(undefined)).toBe(false);
  });

  test("collection guards distinguish arrays, objects and null", () => {
    expect(isArray([])).toBe(true);
    expect(isArray({})).toBe(false);
    expect(isObject({})).toBe(true);
    expect(isObject([])).toBe(false);
    expect(isObject(null)).toBe(false);
    expect(isObject(() => undefined)).toBe(false);
  });

  test("non-empty guards", () => {
    expect(isNonEmptyString("")).toBe(false);
    expect(isNonEmptyString("x")).toBe(true);
    expect(isNonEmptyArray([])).toBe(false);
    expect(isNonEmptyArray([1])).toBe(true);
  });

  test("isPositiveInteger rejects zero, negatives, floats and non-numbers", () => {
    expect(isPositiveInteger(1)).toBe(true);
    expect(isPositiveInteger(0)).toBe(false);
    expect(isPositiveInteger(-1)).toBe(false);
    expect(isPositiveInteger(1.5)).toBe(false);
    expect(isPositiveInteger("1" as unknown)).toBe(false);
  });

  test("isDefined narrows null and undefined", () => {
    expect(isDefined(0)).toBe(true);
    expect(isDefined("")).toBe(true);
    expect(isDefined(null)).toBe(false);
    expect(isDefined(undefined)).toBe(false);
  });
});
