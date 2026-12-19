/** An original, CSS-drawn wash of brand tint behind the auth screens; no photograph is bundled. */
const BACKDROP =
  "radial-gradient(ellipse 80% 60% at 18% 12%, var(--t-background-information) 0%, transparent 62%), radial-gradient(ellipse 70% 55% at 88% 8%, var(--t-background-selected-rest) 0%, transparent 58%), linear-gradient(180deg, var(--t-background-information) 0%, var(--t-background-secondary) 58%, var(--t-background-secondary) 100%)";

/**
 * The backdrop of every auth screen, blurred and faded out toward the bottom. It reaches past
 * the page edges so the blur never shows a soft border. In the dark theme the page keeps its
 * plain themed background instead.
 */
export function AuthBackdrop() {
  return (
    <div
      aria-hidden="true"
      className={
        "slatepencil-pointer-events_none slatepencil-pos_absolute slatepencil-inset_-12 slatepencil-filter_blur(24px) slatepencil-msk-i_linear-gradient(to_bottom,_black_35%,_transparent_100%) [.dark_&]:slatepencil-inset_0 [.dark_&]:slatepencil-bg-c_background.primary [.dark_&]:slatepencil-bg-i_none! [.dark_&]:slatepencil-filter_none [.dark_&]:slatepencil-msk-i_none"
      }
      style={{ backgroundImage: BACKDROP }}
    />
  );
}
