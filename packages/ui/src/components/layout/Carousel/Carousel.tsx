"use client";

import { clsx } from "clsx";
import {
  Children,
  isValidElement,
  useCallback,
  useEffect,
  useState,
  type KeyboardEvent,
  type ReactNode,
} from "react";

import { IconChevronLeft, IconChevronRight } from "../../../icons";
import { useTheme } from "../../../theme";

import { carouselRecipe } from "./Carousel.classes";
import { type CarouselProps } from "./types/CarouselProps";

const styles = carouselRecipe();

const clampIndex = (index: number, slideCount: number) =>
  slideCount <= 0 ? 0 : Math.min(Math.max(index, 0), slideCount - 1);

const getSlideKey = (slide: ReactNode, index: number) =>
  isValidElement(slide) && slide.key !== null ? slide.key : `slide-${index}`;

export const Carousel = ({
  children,
  currentIndex,
  defaultIndex = 0,
  onChange,
  autoPlay = false,
  className,
  style,
  ariaLabel = "Carousel",
}: CarouselProps) => {
  const theme = useTheme();
  const slides = Children.toArray(children);
  const slideCount = slides.length;
  const isControlled = currentIndex !== undefined;
  const [uncontrolledIndex, setUncontrolledIndex] = useState(defaultIndex);
  const [isPointerInside, setIsPointerInside] = useState(false);
  const activeIndex = clampIndex(isControlled ? currentIndex : uncontrolledIndex, slideCount);
  const autoPlayInterval = autoPlay === false ? undefined : autoPlay.interval;
  const isAutoPlayEnabled =
    autoPlayInterval !== undefined && autoPlayInterval > 0 && slideCount > 1;
  const isHoverToPause = autoPlay === false ? false : (autoPlay?.hoverToPause ?? false);
  const isAutoPlayPaused = isHoverToPause && isPointerInside;
  const showNavigation = slideCount > 1;

  const commitIndex = useCallback(
    (nextIndex: number) => {
      if (nextIndex === activeIndex) {
        return;
      }
      if (!isControlled) {
        setUncontrolledIndex(nextIndex);
      }
      onChange?.(nextIndex);
    },
    [activeIndex, isControlled, onChange],
  );

  const goTo = useCallback(
    (index: number) => commitIndex(clampIndex(index, slideCount)),
    [commitIndex, slideCount],
  );

  const stepBy = useCallback(
    (delta: number) => {
      if (slideCount <= 0) {
        return;
      }
      commitIndex((((activeIndex + delta) % slideCount) + slideCount) % slideCount);
    },
    [activeIndex, commitIndex, slideCount],
  );

  useEffect(() => {
    if (!isAutoPlayEnabled || isAutoPlayPaused) {
      return;
    }
    const timeoutId = window.setTimeout(() => stepBy(1), autoPlayInterval);
    return () => window.clearTimeout(timeoutId);
  }, [activeIndex, autoPlayInterval, isAutoPlayEnabled, isAutoPlayPaused, stepBy]);

  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "ArrowLeft") {
      event.preventDefault();
      stepBy(-1);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      stepBy(1);
    }
  };

  return (
    <div
      role="region"
      className={clsx(styles.root, className)}
      style={style}
      aria-roledescription="carousel"
      aria-label={ariaLabel}
      onPointerEnter={isHoverToPause ? () => setIsPointerInside(true) : undefined}
      onPointerLeave={isHoverToPause ? () => setIsPointerInside(false) : undefined}
      onKeyDown={handleKeyDown}
    >
      <div className={styles.frame}>
        <div className={styles.track} style={{ transform: `translateX(-${activeIndex * 100}%)` }}>
          {slides.map((slide, index) => {
            const isCurrent = index === activeIndex;

            return (
              <div
                key={getSlideKey(slide, index)}
                className={styles.slide}
                aria-hidden={isCurrent ? undefined : true}
                inert={!isCurrent}
              >
                {slide}
              </div>
            );
          })}
        </div>
        {showNavigation && (
          <>
            <button
              type="button"
              className={clsx(styles.navButton, styles.previousButton)}
              aria-label="Previous slide"
              onClick={() => stepBy(-1)}
            >
              <IconChevronLeft size={theme.icon.size.md} aria-hidden />
            </button>
            <button
              type="button"
              className={clsx(styles.navButton, styles.nextButton)}
              aria-label="Next slide"
              onClick={() => stepBy(1)}
            >
              <IconChevronRight size={theme.icon.size.md} aria-hidden />
            </button>
          </>
        )}
      </div>
      {showNavigation && (
        <div className={styles.dots}>
          {slides.map((slide, index) => (
            <button
              key={getSlideKey(slide, index)}
              type="button"
              className={styles.dot}
              aria-label={`Go to slide ${index + 1}`}
              aria-current={index === activeIndex || undefined}
              onClick={() => goTo(index)}
            />
          ))}
        </div>
      )}
    </div>
  );
};
