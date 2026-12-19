"use client";

import { clsx } from "clsx";

import { illustrationIconWrapperRecipe } from "./IllustrationIconWrapper.classes";

const styles = illustrationIconWrapperRecipe();

// The deprecated Linaria styled.div forwarded refs and accepted all native
// div props, so the port preserves that contract. `ref` is a plain prop in React 19.
export function IllustrationIconWrapper({ className, ...props }: React.ComponentProps<"div">) {
  return <div className={clsx(styles.root, className)} {...props} />;
}
