"use client";

import { Dialog as DialogPrimitive } from "@base-ui/react/dialog";

import { DialogBody } from "./internal/DialogBody";
import { DialogClose } from "./internal/DialogClose";
import { OverlayPresence } from "../internal/OverlayPresence";
import { DialogDescription } from "./internal/DialogDescription";
import { DialogFooter } from "./internal/DialogFooter";
import { DialogHeader } from "./internal/DialogHeader";
import { DialogPopup } from "./internal/DialogPopup";
import { DialogTitle } from "./internal/DialogTitle";

export const Dialog = {
  createHandle: DialogPrimitive.createHandle,
  Root: DialogPrimitive.Root,
  Presence: OverlayPresence,
  Trigger: DialogPrimitive.Trigger,
  Popup: DialogPopup,
  Title: DialogTitle,
  Description: DialogDescription,
  Close: DialogClose,
  Header: DialogHeader,
  Body: DialogBody,
  Footer: DialogFooter,
};
