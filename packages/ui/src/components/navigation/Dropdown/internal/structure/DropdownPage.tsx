"use client";

import { useCallback, useMemo } from "react";

import { isDefined } from "../../../../../utilities/guards/isDefined";

import { dropdownRecipe } from "../../Dropdown.classes";
import { type DropdownPageProps } from "../../types/structure/DropdownPageProps";
import { DropdownContext } from "../context/DropdownContext";
import { useDropdownContext } from "../context/useDropdownContext";

const styles = dropdownRecipe();

export const DropdownPage = ({ id, type, children }: DropdownPageProps) => {
  const context = useDropdownContext();
  const { registerPage } = context;
  const registerPageType = useCallback(
    (element: HTMLDivElement | null) => {
      if (isDefined(element)) {
        registerPage({ id, type });
      }
    },
    [id, type, registerPage],
  );

  const pageContext = useMemo(
    () => ({ ...context, type: type ?? context.rootType }),
    [context, type],
  );

  if (context.pageId !== id) {
    return null;
  }

  return (
    <DropdownContext value={pageContext}>
      <div
        ref={registerPageType}
        className={styles.page}
        data-dropdown-page-type={type ?? context.rootType}
      >
        {children}
      </div>
    </DropdownContext>
  );
};
