"use client";

import { clsx } from "clsx";
import React from "react";
import { MotionProvider } from "../../utilities/motion/MotionProvider";

import { isDefined } from "../../utilities/guards/isDefined";

import { computeThemeFromCss } from "../internal/computeThemeFromCss";
import { themeCssVariables } from "../generated/themeCssVariables";
import { getThemeContext } from "../internal/getThemeContext";
import { getThemeScopeContext } from "../internal/getThemeScopeContext";
import { resolveExplicitTheme } from "../internal/resolveExplicitTheme";
import { type ThemeContextType } from "../internal/ThemeContextType";
import { type ThemeProviderProps } from "./ThemeProviderProps";
import { type ThemeType } from "../generated/themeTypes";

const applyColorSchemeClass = (colorScheme: "light" | "dark") => {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  if (!root?.classList) return;
  root.classList.toggle("dark", colorScheme === "dark");
  root.classList.toggle("light", colorScheme === "light");
};

export const ThemeProvider = ({
  children,
  colorScheme,
  applyToRoot = true,
  overrides,
  className,
  scale,
  theme: providedTheme,
}: ThemeProviderProps) => {
  const ThemeContext = getThemeContext();
  const ThemeScopeContext = getThemeScopeContext();
  const isScoped = isDefined(overrides) || !applyToRoot;

  const parentThemeContext = React.use(ThemeContext);
  const resolvedProvidedTheme = React.useMemo(
    () => (isDefined(providedTheme) ? resolveExplicitTheme(providedTheme) : undefined),
    [providedTheme],
  );
  const explicitTheme = resolvedProvidedTheme ?? parentThemeContext.explicitTheme;
  const hasExplicitTheme = isDefined(explicitTheme);

  const wrapperRef = React.useRef<HTMLDivElement>(null);

  const [cssTheme, setCssTheme] = React.useState<ThemeType | undefined>(() => {
    if (applyToRoot) {
      applyColorSchemeClass(colorScheme);
    }
    if (hasExplicitTheme) {
      return undefined;
    }
    // First render must be identical on the server and the client, so it uses
    // the var()-reference tree; the layout effect below swaps in the resolved
    // values once hydration has completed.
    return themeCssVariables as unknown as ThemeType;
  });
  const [scopeContainer, setScopeContainer] = React.useState<HTMLElement | null>(null);

  const overridesKey = isDefined(overrides) ? JSON.stringify(overrides) : "";

  React.useLayoutEffect(() => {
    if (applyToRoot) {
      applyColorSchemeClass(colorScheme);
    }

    if (!hasExplicitTheme) {
      setCssTheme(computeThemeFromCss(isScoped ? (wrapperRef.current ?? undefined) : undefined));
    }

    setScopeContainer(isScoped ? wrapperRef.current : null);
  }, [colorScheme, applyToRoot, isScoped, overridesKey, hasExplicitTheme]);

  // The interface scale preference is consumed by the root zoom rule in the
  // app stylesheet through --t-scale-user, which only reads from the html
  // element, so scoped providers ignore the prop instead of writing a value
  // nothing consumes. Computed styles stay unzoomed, so no theme recompute is
  // needed when the value changes. The cleanup is only registered from the
  // branch that set the property, so a provider mounted without a scale can
  // never clear a value another provider owns.
  React.useLayoutEffect(() => {
    if (typeof document === "undefined" || isScoped || !isDefined(scale)) {
      return;
    }

    const scaleTarget = document.documentElement;

    scaleTarget.style.setProperty("--t-scale-user", String(scale));

    return () => {
      scaleTarget.style.removeProperty("--t-scale-user");
    };
  }, [scale, isScoped]);

  const theme = explicitTheme ?? cssTheme ?? parentThemeContext.theme;

  const contextValue = React.useMemo<ThemeContextType>(
    () => ({ theme, colorScheme, explicitTheme }),
    [theme, colorScheme, explicitTheme],
  );

  const content = <MotionProvider>{children}</MotionProvider>;

  if (!isScoped) {
    return <ThemeContext value={contextValue}>{content}</ThemeContext>;
  }

  const overridesStyle = (overrides ?? {}) as React.CSSProperties;

  return (
    <ThemeContext value={contextValue}>
      <ThemeScopeContext value={scopeContainer}>
        <div
          ref={wrapperRef}
          data-theme-scope=""
          className={clsx(applyToRoot ? undefined : colorScheme, className)}
          style={{ display: "contents", ...overridesStyle }}
        >
          {content}
        </div>
      </ThemeScopeContext>
    </ThemeContext>
  );
};
