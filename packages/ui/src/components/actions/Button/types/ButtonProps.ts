import { type ShortcutDefinition } from "../../../typography/Shortcut/types/ShortcutDefinition";
import { type Button as ButtonPrimitive } from "@base-ui/react/button";
import { type ComponentPropsWithRef, type ReactNode } from "react";

import { type ButtonColor } from "./ButtonColor";
import { type ButtonCorners } from "./ButtonCorners";
import { type ButtonElevation } from "./ButtonElevation";
import { type ButtonLoadingPosition } from "./ButtonLoadingPosition";
import { type ButtonSize } from "./ButtonSize";
import { type ButtonVariant } from "./ButtonVariant";
import { type ButtonWidth } from "./ButtonWidth";

export type ButtonProps = Omit<ButtonPrimitive.Props, "color" | "nativeButton" | "role"> &
  Pick<ComponentPropsWithRef<"a">, "href" | "target" | "rel" | "download"> & {
    variant?: ButtonVariant;
    color?: ButtonColor;
    size?: ButtonSize;
    /** `pill` rounds the ends fully: the shape of calls to action on marketing pages. */
    corners?: ButtonCorners;
    /** `full` stretches the button across its container. */
    width?: ButtonWidth;
    /** `raised` adds the soft shadow of a floating action. */
    elevation?: ButtonElevation;
    loading?: boolean;
    loadingPosition?: ButtonLoadingPosition;
    startIcon?: ReactNode;
    endIcon?: ReactNode;
    shortcut?: ShortcutDefinition;
    shortcutJoinLabel?: string;
  };
