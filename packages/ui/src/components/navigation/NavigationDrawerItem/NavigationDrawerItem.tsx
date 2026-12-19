"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";

import { renderSolidIcon } from "../../../icons";
import { isDefined } from "../../../utilities/guards/isDefined";
import { getIconTileColorShades } from "../../data-display/TintedIconTile/internal/getIconTileColorShades";
import { Pill } from "../../data-display/Pill/Pill";
import { Tooltip } from "../../overlays/Tooltip/Tooltip";
import { OverflowingTextWithTooltip } from "../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";
import { useNavigationDrawer } from "../NavigationDrawer/internal/useNavigationDrawer";

import { NavigationDrawerItemBreadcrumb } from "./internal/NavigationDrawerItemBreadcrumb";
import { navigationDrawerItemRecipe } from "./NavigationDrawerItem.classes";
import { type NavigationDrawerItemProps } from "./types/NavigationDrawerItemProps";

const styles = navigationDrawerItemRecipe();

export const NavigationDrawerItem = ({
  label,
  icon: Icon,
  iconThemeColor,
  active = false,
  disabled = false,
  modifier,
  variant = "default",
  subItem,
  rightOptions,
  rightOptionsVisibility = "hover",
  className,
  render,
  ref,
  ...props
}: NavigationDrawerItemProps) => {
  const { expanded } = useNavigationDrawer();
  const isSoon = modifier === "soon";
  const isInert = disabled || isSoon;
  const isLink = isDefined(props.href);
  const isSubItem = isDefined(subItem);
  const hasOptions = expanded && isDefined(rightOptions);
  // The icon is tinted with the palette's shade of the item's colour, so the eye can tell rows
  // apart before it reads the words; without a colour it follows the row.
  const iconColor = isDefined(iconThemeColor)
    ? getIconTileColorShades(iconThemeColor).iconColor
    : undefined;

  const solid = isDefined(Icon)
    ? renderSolidIcon(Icon, { "aria-hidden": true, color: iconColor, className: styles.solid })
    : null;

  const item = useRender({
    defaultTagName: isLink ? "a" : "button",
    render,
    ref,
    state: { active, disabled: isInert, collapsed: !expanded },
    props: {
      ...props,
      type: isDefined(render) || isLink ? undefined : "button",
      className: clsx(styles.root, className),
      "aria-current": active ? "page" : undefined,
      "aria-disabled": isInert || undefined,
      "data-variant": variant,
      "data-sub-item": isSubItem || undefined,
      "data-has-options": hasOptions || undefined,
      children: (
        <>
          {isSubItem && expanded && <NavigationDrawerItemBreadcrumb state={subItem} />}
          {isDefined(Icon) && (
            <span className={styles.icon} data-has-solid={isDefined(solid) || undefined}>
              <Icon aria-hidden color={iconColor} className={styles.outline} />
              {solid}
            </span>
          )}
          <span className={styles.label}>
            {expanded ? <OverflowingTextWithTooltip text={label} /> : label}
          </span>
          {expanded && isDefined(modifier) && (
            <Pill label={isSoon ? "Soon" : "New"} className={styles.pill} />
          )}
        </>
      ),
    },
  });

  const tooltipped = (
    <Tooltip content={label} side="right" sideOffset={8} delay={0} disabled={expanded}>
      {item}
    </Tooltip>
  );

  if (!hasOptions) {
    return tooltipped;
  }

  return (
    <div className={styles.row}>
      {tooltipped}
      <div
        className={styles.options}
        data-visible={rightOptionsVisibility === "always" || undefined}
      >
        {rightOptions}
      </div>
    </div>
  );
};
