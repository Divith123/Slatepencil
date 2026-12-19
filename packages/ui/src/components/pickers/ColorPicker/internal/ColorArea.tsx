"use client";

import { useRef, type CSSProperties, type KeyboardEvent, type PointerEvent } from "react";

import { colorPickerRecipe } from "../ColorPicker.classes";

const styles = colorPickerRecipe();

const clamp = (value: number) => Math.min(100, Math.max(0, value));

export const ColorArea = ({
  hue,
  saturation,
  brightness,
  onChange,
  disabled,
}: {
  hue: number;
  saturation: number;
  brightness: number;
  onChange: (saturation: number, brightness: number) => void;
  disabled: boolean;
}) => {
  const areaRef = useRef<HTMLDivElement>(null);

  const moveTo = (clientX: number, clientY: number) => {
    const rect = areaRef.current?.getBoundingClientRect();
    if (rect === undefined || rect.width === 0 || rect.height === 0) {
      return;
    }
    onChange(
      clamp(((clientX - rect.left) / rect.width) * 100),
      clamp((1 - (clientY - rect.top) / rect.height) * 100),
    );
  };

  const handlePointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (disabled) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    moveTo(event.clientX, event.clientY);
  };

  const handlePointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      moveTo(event.clientX, event.clientY);
    }
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.shiftKey ? 10 : 1;
    const moves: Record<string, [number, number]> = {
      ArrowLeft: [-step, 0],
      ArrowRight: [step, 0],
      ArrowUp: [0, step],
      ArrowDown: [0, -step],
    };
    const move = moves[event.key];
    if (disabled || move === undefined) {
      return;
    }
    event.preventDefault();
    onChange(clamp(saturation + move[0]), clamp(brightness + move[1]));
  };

  return (
    <div
      ref={areaRef}
      className={styles.area}
      style={{ "--tw-color-picker-hue": hue } as CSSProperties}
      role="slider"
      tabIndex={disabled ? -1 : 0}
      aria-label="Saturation and brightness"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(saturation)}
      aria-valuetext={`Saturation ${Math.round(saturation)}%, brightness ${Math.round(brightness)}%`}
      aria-disabled={disabled || undefined}
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onKeyDown={handleKeyDown}
    >
      <span
        className={styles.areaThumb}
        style={{ insetInlineStart: `${saturation}%`, insetBlockStart: `${100 - brightness}%` }}
      />
    </div>
  );
};
