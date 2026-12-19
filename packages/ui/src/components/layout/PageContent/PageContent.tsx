import { clsx } from "clsx";

import { pageContentRecipe } from "./PageContent.classes";
import { type PageContentProps } from "./types/PageContentProps";

const styles = pageContentRecipe();

export const PageContent = ({ className, ...props }: PageContentProps) => (
  <div {...props} className={clsx(styles.root, className)} />
);
