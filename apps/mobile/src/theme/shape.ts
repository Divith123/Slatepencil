// Corners are continuous (squircle) curves on iOS. Android draws them as
// ordinary rounded corners, as React Native has no continuous curve there. The radii are the
// web's `--t-border-radius-*` as rendered where corners are squircles (the token doubled): md 8
// shows as 16, lg 16 as 32.

/** Buttons, inputs, chips and tags: fully rounded ends (`--t-border-radius-pill`). */
export const pill = { borderRadius: 999, borderCurve: "continuous" } as const;

/** Tiles and cards: `--t-border-radius-md`. */
export const tile = { borderRadius: 16, borderCurve: "continuous" } as const;

/** The height of every control a finger presses: round buttons, fields and buttons share it. */
export const CONTROL = 48;
