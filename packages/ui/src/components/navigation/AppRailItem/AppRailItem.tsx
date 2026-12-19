"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { renderSolidIcon } from "../../../icons";
import { isDefined } from "../../../utilities/guards/isDefined";
import { Tooltip } from "../../overlays/Tooltip/Tooltip";

import { appRailItemRecipe } from "./AppRailItem.classes";
import { type AppRailItemProps } from "./types/AppRailItemProps";

const styles = appRailItemRecipe();

export const AppRailItem = ({
  label,
  icon: Icon,
  leading,
  badge,
  active = false,
  disabled = false,
  className,
  render,
  ref,
  ...props
}: AppRailItemProps) => {
  // The outline and the solid icon are both drawn; CSS shows the solid one while the item is selected
  // or its menu is open.
  const solid = isDefined(Icon)
    ? renderSolidIcon(Icon, { "aria-hidden": true, className: styles.solid })
    : null;

  const item = useRender({
    defaultTagName: "button",
    render,
    ref,
    state: { active, disabled },
    props: {
      ...props,
      type: isDefined(render) ? undefined : "button",
      className: clsx(styles.item, className),
      "aria-label": isDefined(badge) ? `${label}, ${badge}` : label,
      "aria-current": active ? "true" : undefined,
      "aria-disabled": disabled || undefined,
      "data-active": active || undefined,
      "data-disabled": disabled || undefined,
      children: (
        <>
          <span className={styles.visual} data-has-solid={isDefined(solid) || undefined}>
            {isDefined(leading) ? (
              leading
            ) : isDefined(Icon) ? (
              <>
                <Icon aria-hidden className={styles.outline} />
                {solid}
              </>
            ) : null}
            {isDefined(badge) && <span className={styles.dot} aria-hidden />}
          </span>
          <span className={styles.label} aria-hidden>
            {label}
          </span>
        </>
      ),
    },
  });

  return (
    <Tooltip content={label} side="right" sideOffset={8} delay={300}>
      {item}
    </Tooltip>
  );
};
