"use client";

import { clsx } from "clsx";
import {
  cloneElement,
  useEffect,
  useSyncExternalStore,
  type ReactElement,
  type ReactNode,
} from "react";

import { Checkbox } from "../../../selection/Checkbox/Checkbox";
import { CheckboxGroup } from "../../../selection/Checkbox/internal/CheckboxGroup";

import { formRecipe } from "../Form.classes";
import { useFormSettings } from "./FormContext";
import { type FormRule } from "./FormStore";

const styles = formRecipe();

export type FormItemProps = {
  field: string;
  label?: ReactNode;
  rules?: FormRule[];
  required?: boolean;
  validateStatus?: "error" | "success" | "warning";
  help?: ReactNode;
  extra?: ReactNode;
  className?: string;
  "data-field"?: string;
  children: ReactElement;
};

function seedFor(child: ReactElement): unknown {
  if (child.type === Checkbox) return false;
  if (child.type === CheckboxGroup) return [];
  return "";
}

export function FormItem({
  field,
  label,
  rules,
  required,
  validateStatus,
  help,
  extra,
  className,
  "data-field": dataField,
  children,
}: FormItemProps) {
  const { store, layout, requiredSymbol } = useFormSettings();

  // Seed before the first injected render so controlled inputs never flip
  // from uncontrolled to controlled (React warns on that transition).
  const childProps = children.props as Record<string, unknown>;
  if (!store.has(field)) {
    store.seed(
      field,
      childProps.defaultValue !== undefined ? childProps.defaultValue : seedFor(children),
    );
  }

  // The store starts from the same seeds on the server, so its snapshot is the server's too.
  const snapshot = useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);

  // Rules are read from a ref at validation time, so inline rule arrays on
  // every render never churn registration.
  store.setRules(field, rules ?? []);
  useEffect(() => () => store.unregister(field), [store, field]);

  const ownError = snapshot.errors[field];
  const externalError = validateStatus === "error" && help;
  const showError = externalError ? help : (ownError ?? null);
  const isRequired = required ?? rules?.some((rule) => rule.required) ?? false;
  const controlId = typeof childProps.id === "string" ? childProps.id : field;

  const injected: Record<string, unknown> = {};
  if (childProps.value === undefined && childProps.checked === undefined) {
    if (children.type === Checkbox) {
      injected.checked = Boolean(snapshot.values[field]);
      injected.onCheckedChange = (next: unknown) => store.setValue(field, next);
    } else {
      injected.value = snapshot.values[field];
      injected.onValueChange = (next: unknown) => store.setValue(field, next);
    }
  }
  if (childProps.id === undefined) injected.id = controlId;
  if (childProps["aria-invalid"] === undefined && showError) {
    injected["aria-invalid"] = true;
  }
  if (childProps["aria-describedby"] === undefined && showError) {
    injected["aria-describedby"] = `${field}-error`;
  }

  const control = Object.keys(injected).length === 0 ? children : cloneElement(children, injected);

  return (
    <div
      className={clsx(styles.item, layout === "horizontal" && styles.horizontalItem, className)}
      data-field={dataField ?? field}
    >
      {label ? (
        <label className={styles.label} htmlFor={controlId}>
          {label}
          {isRequired ? (
            <span
              className={styles.required}
              data-position={requiredSymbol.position}
              aria-hidden="true"
            >
              *
            </span>
          ) : null}
        </label>
      ) : null}
      <div className={styles.control}>
        {control}
        {showError ? (
          <div className={styles.error} id={`${field}-error`} role="alert">
            {showError}
          </div>
        ) : null}
        {extra ? <div className={styles.extra}>{extra}</div> : null}
      </div>
    </div>
  );
}
