"use client";

import { clsx } from "clsx";

import { IconChevronDown } from "../../../icons";
import { isRenderableSlot } from "../../../utilities/guards/isRenderableSlot";
import { Text } from "../../typography/Text/Text";
import { Dropdown } from "../Dropdown/Dropdown";
import { useNavigationDrawer } from "../NavigationDrawer/internal/useNavigationDrawer";

import { navigationDrawerHeaderRecipe } from "./NavigationDrawerHeader.classes";
import { type NavigationDrawerHeaderProps } from "./types/NavigationDrawerHeaderProps";

const styles = navigationDrawerHeaderRecipe();

export const NavigationDrawerHeader = ({
  icon,
  title,
  menu,
  menuWidth = 200,
  actions,
  collapsedActions,
  border = "line",
  className,
  ...props
}: NavigationDrawerHeaderProps) => {
  const { expanded } = useNavigationDrawer();
  const hasMenu = isRenderableSlot(menu);

  const identity = (
    <>
      {isRenderableSlot(icon) && <span className={styles.icon}>{icon}</span>}
      {expanded && isRenderableSlot(title) && (
        <Text render={<span />} weight="medium" overflow="ellipsis">
          {title}
        </Text>
      )}
      {expanded && hasMenu && <IconChevronDown className={styles.chevron} aria-hidden />}
    </>
  );

  return (
    <div {...props} className={clsx(styles.root, className)}>
      <div className={styles.row} data-borderless={border === "none" || undefined}>
        {hasMenu ? (
          <Dropdown.Root type="menu">
            <Dropdown.Trigger className={styles.chip} data-collapsed={!expanded || undefined}>
              {identity}
            </Dropdown.Trigger>
            <Dropdown.Content
              side="bottom"
              align="start"
              sideOffset={-31}
              alignOffset={-4}
              width={menuWidth}
            >
              {menu}
            </Dropdown.Content>
          </Dropdown.Root>
        ) : (
          <div className={styles.chip} data-collapsed={!expanded || undefined}>
            {identity}
          </div>
        )}
        {expanded && isRenderableSlot(actions) && <div className={styles.actions}>{actions}</div>}
      </div>
      {!expanded && isRenderableSlot(collapsedActions) && (
        <div className={styles.collapsedActions}>{collapsedActions}</div>
      )}
    </div>
  );
};
