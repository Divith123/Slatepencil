import { type ComponentPropsWithRef } from "react";

export type TableHeaderProps = Omit<ComponentPropsWithRef<"div">, "onClick"> & {
  align?: "left" | "center" | "right";
};
