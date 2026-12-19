"use client";

import { clsx } from "clsx";
import { useMemo, useState, type CSSProperties } from "react";

import { isDefined } from "../../../utilities/guards/isDefined";
import { ResizeHandle } from "../../layout/ResizeHandle/ResizeHandle";

import { NAVIGATION_DRAWER_SIZES } from "./internal/NavigationDrawerSizes";
import { NavigationDrawerContext } from "./internal/NavigationDrawerContext";
import { navigationDrawerRecipe } from "./NavigationDrawer.classes";
import { type NavigationDrawerProps } from "./types/NavigationDrawerProps";

const styles = navigationDrawerRecipe();

export const NavigationDrawer = ({
  expanded,
  onExpandedChange,
  width,
  onWidthChange,
  minWidth = NAVIGATION_DRAWER_SIZES.min,
  maxWidth = NAVIGATION_DRAWER_SIZES.max,
  rail,
  header,
  footer,
  resizeLabel = "Resize navigation",
  className,
  style,
  children,
  ...props
}: NavigationDrawerProps) => {
  const [isResizing, setIsResizing] = useState(false);
  const [liveWidth, setLiveWidth] = useState<number | null>(null);
  const hasRail = isDefined(rail);
  const context = useMemo(() => ({ expanded }), [expanded]);

  const finishResize = () => {
    setIsResizing(false);
    setLiveWidth(null);
  };

  return (
    <NavigationDrawerContext value={context}>
      <div
        {...props}
        className={clsx(styles.root, className)}
        data-expanded={expanded || undefined}
        data-has-rail={hasRail || undefined}
        data-resizing={isResizing || undefined}
        style={
          {
            ...style,
            "--tw-navigation-drawer-width": `${liveWidth ?? width}px`,
          } as CSSProperties
        }
      >
        {hasRail && <div className={styles.rail}>{rail}</div>}
        <div className={styles.clip}>
          <div className={styles.container}>
            {header}
            <div className={styles.body}>{children}</div>
            {isDefined(footer) && <div className={styles.footer}>{footer}</div>}
          </div>
        </div>
        {expanded && (
          <ResizeHandle
            edge="right"
            className={styles.handle}
            aria-label={resizeLabel}
            min={minWidth}
            max={maxWidth}
            value={liveWidth ?? width}
            onResizeStart={() => setIsResizing(true)}
            onValueChange={setLiveWidth}
            onValueCommitted={(nextWidth) => {
              onWidthChange(nextWidth);
              finishResize();
            }}
            onResizeEnd={finishResize}
            onActivate={() => onExpandedChange(false)}
          >
            {null}
          </ResizeHandle>
        )}
      </div>
    </NavigationDrawerContext>
  );
};
