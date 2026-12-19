import type { ElementType, Key } from "react";
import { jsx as createJsx, jsxs as createJsxs } from "react/jsx-runtime";
import Svg, { G, Mask, Path, Rect } from "react-native-svg";

const ELEMENTS: Record<string, ElementType> = {
  svg: Svg,
  g: G,
  mask: Mask,
  path: Path,
  rect: Rect,
};

function nativeType(type: ElementType): ElementType {
  if (typeof type !== "string") return type;
  const native = ELEMENTS[type];
  if (!native) throw new Error(`Unsupported Boring Avatars SVG element: ${type}`);
  return native;
}

function nativeProps(props: Record<string, unknown>) {
  return Object.fromEntries(
    Object.entries(props).filter(([name]) => name !== "xmlns" && name !== "role"),
  );
}

export function jsx(type: ElementType, props: Record<string, unknown>, key?: Key) {
  return createJsx(nativeType(type), nativeProps(props), key);
}

export function jsxs(type: ElementType, props: Record<string, unknown>, key?: Key) {
  return createJsxs(nativeType(type), nativeProps(props), key);
}
