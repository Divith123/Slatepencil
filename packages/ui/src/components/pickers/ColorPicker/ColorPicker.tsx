"use client";

import { clsx } from "clsx";
import { useState } from "react";

import { Input } from "../../inputs/Input/Input";
import { Popover } from "../../overlays/Popover/Popover";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { ColorArea } from "./internal/ColorArea";
import { HueSlider } from "./internal/HueSlider";
import { colorPickerRecipe } from "./ColorPicker.classes";
import { type ColorPickerProps } from "./types/ColorPickerProps";
import { hexToHsv, hsvToHex, normalizeHex, type Hsv } from "./internal/colorConversion";

const styles = colorPickerRecipe();

const FALLBACK_COLOR: Hsv = { h: 220, s: 60, v: 85 };

export const ColorPicker = ({
  value,
  onChange,
  presets,
  disabled = false,
  children,
  title = "Pick a colour",
  className,
}: ColorPickerProps) => {
  const [open, setOpen] = useState(false);
  const [hsv, setHsv] = useState<Hsv>(() => hexToHsv(value ?? "") ?? FALLBACK_COLOR);
  const [previousValue, setPreviousValue] = useState(value);
  const [draft, setDraft] = useState<string | null>(null);

  // A value set from outside, such as a preset or the app's own field, moves the picker with it.
  // Hue and saturation survive a round trip through hex only while they are meaningful, so the
  // picker keeps its own copy and follows the prop only when the colour really differs.
  if (value !== previousValue) {
    setPreviousValue(value);
    const next = hexToHsv(value ?? "");
    if (next !== null && hsvToHex(hsv) !== normalizeHex(value)) {
      setHsv(next);
    }
  }

  const currentHex = hsvToHex(hsv);
  const selectedHex = normalizeHex(value);

  const commit = (next: Hsv) => {
    setHsv(next);
    setDraft(null);
    onChange?.(hsvToHex(next));
  };

  const selectPreset = (preset: string) => {
    const next = hexToHsv(preset);
    if (next !== null) {
      setHsv(next);
    }
    setDraft(null);
    onChange?.(preset);
    setOpen(false);
  };

  const handleHexInput = (text: string) => {
    setDraft(text);
    const next = hexToHsv(text);
    if (next !== null) {
      setHsv(next);
      onChange?.(normalizeHex(text) ?? text);
    }
  };

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger render={children} disabled={disabled} />
      <Popover.Popup
        side="bottom"
        align="start"
        className={mergeClassNames(clsx(styles.popup), className)}
      >
        <Popover.Title className={styles.title}>{title}</Popover.Title>
        {presets !== undefined && presets.length > 0 && (
          <div className={styles.swatches}>
            {presets.map((preset) => (
              <button
                key={preset}
                type="button"
                className={styles.swatch}
                style={{ backgroundColor: preset }}
                data-selected={selectedHex === normalizeHex(preset) || undefined}
                aria-label={`Select ${preset}`}
                disabled={disabled}
                onClick={() => selectPreset(preset)}
              />
            ))}
          </div>
        )}
        <div className={styles.custom}>
          <ColorArea
            hue={hsv.h}
            saturation={hsv.s}
            brightness={hsv.v}
            disabled={disabled}
            onChange={(s, v) => commit({ ...hsv, s, v })}
          />
          <HueSlider hue={hsv.h} disabled={disabled} onChange={(h) => commit({ ...hsv, h })} />
          <div className={styles.hexRow}>
            <span className={styles.preview} style={{ backgroundColor: currentHex }} aria-hidden />
            <Input
              size="sm"
              aria-label="Hex colour"
              spellCheck={false}
              autoComplete="off"
              maxLength={7}
              disabled={disabled}
              value={draft ?? currentHex.toUpperCase()}
              onValueChange={handleHexInput}
              onBlur={() => setDraft(null)}
            />
          </div>
        </div>
      </Popover.Popup>
    </Popover.Root>
  );
};
