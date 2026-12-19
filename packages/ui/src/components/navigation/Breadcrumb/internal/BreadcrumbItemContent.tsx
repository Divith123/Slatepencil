"use client";

import { useRender } from "@base-ui/react/use-render";
import { isString } from "../../../../utilities/guards/guards";

import { isDefined } from "../../../../utilities/guards/isDefined";

import { breadcrumbRecipe } from "../Breadcrumb.classes";
import { type BreadcrumbItem } from "../types/BreadcrumbItem";

const styles = breadcrumbRecipe();

type BreadcrumbItemContentProps = BreadcrumbItem & {
  current: boolean;
};

export const BreadcrumbItemContent = ({
  children,
  href,
  render,
  title,
  current,
}: BreadcrumbItemContentProps) => {
  return useRender({
    defaultTagName: isDefined(href) ? "a" : "span",
    render,
    props: {
      children,
      href,
      title: title ?? (isString(children) ? children : undefined),
      "aria-current": current ? "page" : undefined,
      "data-linked": isDefined(href) || undefined,
      className: styles.content,
    },
  });
};
