import { type CSSProperties, type ReactNode } from "react";

type CarouselAutoPlay = {
  /** Milliseconds between two automatic advances. */
  interval: number;
  /** Pauses the autoplay while the pointer rests on the carousel. */
  hoverToPause?: boolean;
};

export type CarouselProps = {
  /** Slide elements, one per slide. */
  children: ReactNode;
  /** Controlled slide index. The parent owns the state when set. */
  currentIndex?: number;
  /** Slide index used while uncontrolled. */
  defaultIndex?: number;
  onChange?: (index: number) => void;
  /** Automatic advancing, or `false` to keep the carousel still. */
  autoPlay?: CarouselAutoPlay | false;
  className?: string;
  style?: CSSProperties;
  /** Accessible name of the carousel region. */
  ariaLabel?: string;
};
