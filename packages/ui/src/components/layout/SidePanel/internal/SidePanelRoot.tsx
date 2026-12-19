"use client";

import { clsx } from "clsx";
import { useState, type CSSProperties } from "react";

import { ResizeHandle } from "../../ResizeHandle/ResizeHandle";

import { SIDE_PANEL_SIZES, type SidePanelRootProps } from "../types/SidePanelProps";

import { sidePanelRecipe } from "../SidePanel.classes";

const styles = sidePanelRecipe();

export const SidePanelRoot = ({
  open,
  width = SIDE_PANEL_SIZES.default,
  onWidthChange,
  className,
  style,
  children,
  ref,
  ...props
}: SidePanelRootProps) => {
  const [liveWidth, setLiveWidth] = useState<number | null>(null);
  const [resizing, setResizing] = useState(false);

  const finishResize = () => {
    setResizing(false);
    setLiveWidth(null);
  };

  return (
    <div
      data-state={open ? "open" : "closed"}
      className={styles.slot}
      data-open={open || undefined}
      data-resizing={resizing || undefined}
      style={{ "--tw-side-panel-width": `${liveWidth ?? width}px` } as CSSProperties}
    >
      <aside
        {...props}
        ref={ref}
        // A closed panel keeps its content for the slide-out but must not be reachable.
        inert={!open}
        className={clsx(styles.panel, className)}
        style={style as CSSProperties}
      >
        {open ? (
          <ResizeHandle
            edge="left"
            className={styles.handle}
            aria-label="Resize panel"
            min={SIDE_PANEL_SIZES.min}
            max={SIDE_PANEL_SIZES.max}
            value={liveWidth ?? width}
            onResizeStart={() => setResizing(true)}
            onValueChange={setLiveWidth}
            onValueCommitted={(next) => {
              onWidthChange?.(next);
              finishResize();
            }}
            onResizeEnd={finishResize}
          >
            {null}
          </ResizeHandle>
        ) : null}
        {children}
      </aside>
    </div>
  );
};
