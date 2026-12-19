"use client";

import { useRender } from "@base-ui/react/use-render";
import { clsx } from "clsx";
import { useSyncExternalStore } from "react";
import { createPortal } from "react-dom";

import { useProvidedTextDirection } from "../../layout/DirectionProvider/internal/useProvidedTextDirection";
import { useThemeContainer } from "../../../theme";
import { isDefined } from "../../../utilities/guards/isDefined";

import { toasterRecipe } from "./Toaster.classes";
import { ToasterItems } from "./internal/ToasterItems";
import { ToasterLifecycleEffect } from "./internal/ToasterLifecycleEffect";
import { type ToasterProps } from "./types/ToasterProps";

const styles = toasterRecipe();

const subscribeMounted = () => () => {};

export const Toaster = ({
  container,
  getToastProps,
  className,
  render,
  ref,
  ...props
}: ToasterProps) => {
  // React's documented hydration gate: the server snapshot is false, the
  // client's is true, so React re-renders once after hydration without an
  // effect ever calling setState.
  const mounted = useSyncExternalStore(
    subscribeMounted,
    () => true,
    () => false,
  );
  const themeContainer = useThemeContainer();
  const direction = useProvidedTextDirection();
  const target =
    container === undefined
      ? (themeContainer ?? (typeof document === "undefined" ? null : document.body))
      : container;

  const element = useRender({
    render,
    ref,
    props: {
      role: "region",
      dir: direction,
      "aria-label": "Notifications",
      ...props,
      className: clsx(styles.root, className),
      children: (
        <>
          <ToasterLifecycleEffect />
          <ToasterItems getToastProps={getToastProps} />
        </>
      ),
    },
  });

  // The portal attaches after mount: the server and the hydration pass both
  // render null, so the client's first render matches the HTML exactly.
  return mounted && isDefined(target) ? createPortal(element, target) : null;
};
