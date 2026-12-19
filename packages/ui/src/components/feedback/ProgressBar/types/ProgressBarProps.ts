/** Motion a bar can have: it grows in when it appears, a glint sweeps it, the fill springs. */
export type ProgressBarEffect = "grow-in" | "glint" | "spring";

export type ProgressBarProps = {
  value: number;
  size?: "sm" | "md";
  className?: string;
  barColor?: string;
  backgroundColor?: string;
  /** The ends of the bar and its fill: `rounded` for product screens. */
  shape?: "square" | "rounded";
  /** Motion to add; a bar is still by default. */
  effects?: readonly ProgressBarEffect[];
  /** `visible` keeps a sliver of fill showing for any value above zero; `none` draws the true width. */
  minimumFill?: "visible" | "none";
  ariaLabel?: string;
  onGrowInComplete?: () => void;
};
