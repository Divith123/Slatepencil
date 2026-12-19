import type { ComponentType } from "react";
import Svg, { Circle, Ellipse, Line, Path, Polygon, Polyline, Rect } from "react-native-svg";

type IconElement = { tag: keyof typeof SHAPES; attributes: Record<string, string> };

type IconDefinition = {
  viewBox: string;
  elements: readonly IconElement[];
};

type Props = {
  icon: IconDefinition;
  size: number;
  color: string;
};

const SHAPES: Record<string, ComponentType<Record<string, unknown>>> = {
  path: Path,
  circle: Circle,
  rect: Rect,
  line: Line,
  polyline: Polyline,
  polygon: Polygon,
  ellipse: Ellipse,
};

const camel = (name: string) =>
  name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase());

// Remix Icon ships icons as SVG files; scripts/generate-icons.mjs turns the ones the
// app uses into data (tag + attributes), so any icon can be drawn with react-native-svg
// without a second icon set. Icons that use gradients, masks or clip paths are not supported.
export function Icon({ icon, size, color }: Props) {
  return (
    <Svg width={size} height={size} viewBox={icon.viewBox} aria-hidden>
      {icon.elements.map((element, index) => {
        const Shape = SHAPES[element.tag];
        const props: Record<string, unknown> = {};
        for (const [name, value] of Object.entries(element.attributes)) {
          props[camel(name)] = value === "currentColor" ? color : value;
        }
        return <Shape key={index} {...props} />;
      })}
    </Svg>
  );
}
