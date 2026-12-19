"use client";

import { useRef, type KeyboardEvent, type PointerEvent } from "react";

import { colorPickerRecipe } from "../ColorPicker.classes";

const styles = colorPickerRecipe();

export const HueSlider = ({
  hue,
  onChange,
  disabled,
}: {
  hue: number;
  onChange: (hue: number) => void;
  disabled: boolean;
}) => {
  const trackRef = useRef<HTMLDivElement>(null);

  const moveTo = (clientX: number) => {
    const rect = trackRef.current?.getBoundingClientRect();
    if (rect === undefined || rect.width === 0) {
      return;
    }
    onChange(Math.min(360, Math.max(0, ((clientX - rect.left) / rect.width) * 360)));
  };

  const handlePointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (disabled) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    moveTo(event.clientX);
  };

  const handlePointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      moveTo(event.clientX);
    }
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const step = event.shiftKey ? 10 : 1;
    const delta = event.key === "ArrowRight" || event.key === "ArrowUp" ? step : 0;
    const negative = event.key === "ArrowLeft" || event.key === "ArrowDown" ? -step : 0;
    if (disabled || delta + negative === 0) {
      return;
    }
    event.preventDefault();
    onChange(Math.min(360, Math.max(0, hue + delta + negative)));
  };

  return (
    <div
      ref={trackRef}
      className={styles.hue}
      role="slider"
      tabIndex={disabled ? -1 : 0}
      aria-label="Hue"
      aria-valuemin={0}
      aria-valuemax={360}
      aria-valuenow={Math.round(hue)}
      aria-disabled={disabled || undefined}
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onKeyDown={handleKeyDown}
    >
      <span className={styles.hueThumb} style={{ insetInlineStart: `${(hue / 360) * 100}%` }} />
    </div>
  );
};
