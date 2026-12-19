"use client";

import { isNonEmptyString, isString } from "../../../../utilities/guards/guards";
import { type ReactNode } from "react";

import { MenuItemIcon } from "./icon/MenuItemIcon";
import { MenuItemIconBoxContainer } from "./icon/MenuItemIconBoxContainer";
import { MenuItemIconWithGripSwap } from "./icon/MenuItemIconWithGripSwap";
import {
  StyledDraggableItem,
  StyledMenuItemContextualText,
  StyledMenuItemLabel,
  StyledMenuItemLeftContent,
  StyledRightMenuItemContextualText,
} from "./StyledMenuItemBase";
import { type MenuItemDraggableGripMode } from "../types/MenuItemDraggableGripMode";
import { type MenuItemIconContainer } from "../types/MenuItemIconContainer";
import { OverflowingTextWithTooltip } from "../../../typography/OverflowingTextWithTooltip/OverflowingTextWithTooltip";
import { IconGripVertical, type IconComponent } from "../../../../icons";
import { type ThemeColor, themeCssVariables, useTheme } from "../../../../theme";

import { menuItemLeftContentRecipe } from "./MenuItemLeftContent.classes";

const styles = menuItemLeftContentRecipe();

type MenuItemLeftContentProps = {
  className?: string;
  LeftComponent?: ReactNode;
  LeftIcon: IconComponent | null | undefined;
  iconThemeColor?: ThemeColor | null;
  iconContainer?: MenuItemIconContainer;
  gripMode?: MenuItemDraggableGripMode;
  disabled?: boolean;
  text: ReactNode;
  contextualText?: ReactNode;
  contextualTextPosition?: "left" | "right";
};

export const MenuItemLeftContent = ({
  className,
  LeftComponent,
  LeftIcon,
  iconThemeColor,
  iconContainer = "none",
  text,
  contextualText,
  contextualTextPosition = "left",
  gripMode = "never",
  disabled = false,
}: MenuItemLeftContentProps) => {
  const theme = useTheme();

  const hasContainer = iconContainer !== "none";

  const gripIconColor = hasContainer
    ? themeCssVariables.font.color.tertiary
    : disabled
      ? themeCssVariables.font.color.extraLight
      : themeCssVariables.font.color.light;

  return (
    <StyledMenuItemLeftContent className={className}>
      {gripMode === "always" &&
        (hasContainer ? (
          <MenuItemIconBoxContainer background={iconContainer}>
            <StyledDraggableItem>
              <IconGripVertical size={theme.icon.size.md} color={gripIconColor} />
            </StyledDraggableItem>
          </MenuItemIconBoxContainer>
        ) : (
          <StyledDraggableItem>
            <IconGripVertical size={theme.icon.size.md} color={gripIconColor} />
          </StyledDraggableItem>
        ))}
      {gripMode === "onHover" ? (
        <MenuItemIconWithGripSwap
          LeftIcon={LeftIcon}
          iconThemeColor={iconThemeColor}
          iconContainer={iconContainer}
          gripIconColor={gripIconColor}
        />
      ) : (
        <MenuItemIcon Icon={LeftIcon} iconThemeColor={iconThemeColor} container={iconContainer} />
      )}
      {LeftComponent}
      <StyledMenuItemLabel>
        {isString(text) ? (
          <div className={styles.mainText}>
            <OverflowingTextWithTooltip text={text} />
          </div>
        ) : (
          text
        )}
        {contextualTextPosition === "left" && (
          <>
            {isString(contextualText)
              ? isNonEmptyString(contextualText) && (
                  <StyledMenuItemContextualText>
                    <OverflowingTextWithTooltip
                      text={`· ${contextualText}`}
                      tooltipContent={contextualText}
                    />
                  </StyledMenuItemContextualText>
                )
              : contextualText}
          </>
        )}
      </StyledMenuItemLabel>
      {contextualTextPosition === "right" && (
        <div className={styles.menuItemLabelRight}>
          <StyledRightMenuItemContextualText>
            {isString(contextualText) ? (
              <OverflowingTextWithTooltip text={contextualText} />
            ) : (
              contextualText
            )}
          </StyledRightMenuItemContextualText>
        </div>
      )}
    </StyledMenuItemLeftContent>
  );
};
