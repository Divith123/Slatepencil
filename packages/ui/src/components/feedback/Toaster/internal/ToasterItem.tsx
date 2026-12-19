"use client";

import { useRef } from "react";

import { Toast } from "../../Toast/Toast";
import { type ToastEntry } from "../../Toast/internal/types/ToastEntry";

import { toasterRecipe } from "../Toaster.classes";
import { type ToasterProps } from "../types/ToasterProps";
import { ToasterItemExitEffect } from "./ToasterItemExitEffect";

const styles = toasterRecipe();

type ToasterItemProps = {
  toastEntry: ToastEntry;
  getToastProps?: ToasterProps["getToastProps"];
  onClose: (id: string) => void;
};

export const ToasterItem = ({ toastEntry, getToastProps, onClose }: ToasterItemProps) => {
  const { notification, status } = toastEntry;
  const { id, ...toastProps } = notification;
  const elementRef = useRef<HTMLDivElement>(null);

  return (
    <>
      <div
        ref={elementRef}
        className={styles.item}
        data-exiting={status === "closing" || undefined}
        inert={status === "closing"}
      >
        <div className={styles.itemContent}>
          <Toast
            {...toastProps}
            {...getToastProps?.(notification)}
            id={id}
            onClose={() => onClose(id)}
          />
        </div>
      </div>
      <ToasterItemExitEffect elementRef={elementRef} toastEntry={toastEntry} />
    </>
  );
};
