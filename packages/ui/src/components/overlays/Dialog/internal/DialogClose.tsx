"use client";

import { Dialog as DialogPrimitive } from "@base-ui/react/dialog";
import { Button } from "../../../actions/Button/Button";

export function DialogClose(props: DialogPrimitive.Close.Props) {
  return <DialogPrimitive.Close render={<Button />} {...props} />;
}
