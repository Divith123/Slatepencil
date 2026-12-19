"use client";

import { useLayoutEffect } from "react";

import { isDefined } from "../../../../../utilities/guards/isDefined";

import { getDropdownSearchTarget } from "./getDropdownSearchTarget";
import { useDropdownContext } from "../context/useDropdownContext";

type DropdownSearchTargetEffectProps = {
  content: HTMLDivElement | null;
};

export const DropdownSearchTargetEffect = ({ content }: DropdownSearchTargetEffectProps) => {
  const { setSearchTargetId } = useDropdownContext();

  useLayoutEffect(() => {
    if (!isDefined(content)) {
      return;
    }

    const updateSearchTarget = () => setSearchTargetId(getDropdownSearchTarget(content)?.id);

    updateSearchTarget();

    const observer = new MutationObserver(updateSearchTarget);

    observer.observe(content, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["disabled", "aria-disabled"],
    });

    return () => {
      observer.disconnect();
      setSearchTargetId(undefined);
    };
  }, [content, setSearchTargetId]);

  return null;
};
