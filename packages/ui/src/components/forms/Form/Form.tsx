"use client";

import { clsx } from "clsx";
import {
  useEffect,
  useMemo,
  useState,
  useSyncExternalStore,
  type FormEvent,
  type ReactNode,
} from "react";

import { FormItem } from "./internal/FormItem";
import { formRecipe } from "./Form.classes";
import { FormContext, type FormSettings } from "./internal/FormContext";
import { FormStore, type FormValues } from "./internal/FormStore";

const styles = formRecipe();

export type FormInstance<T extends FormValues = FormValues> = {
  getFieldValue(field: keyof T & string): unknown;
  getFieldsValue(): Partial<T>;
  setFieldsValue(values: Partial<T>): void;
  setFields(fields: Record<string, { error?: { message: string }; value?: unknown }>): void;
  getFieldError(field: keyof T & string): string[];
  validateFields(): Promise<{ values: Partial<T>; errors: Record<string, string> }>;
  reset(): void;
  store: FormStore;
};

export type FormProps<T extends FormValues = FormValues> = {
  form?: FormInstance<T>;
  layout?: "vertical" | "horizontal";
  initialValues?: Partial<T>;
  onValuesChange?: (values: Partial<T>, changed: Partial<T>) => void;
  onSubmit?: (values: Partial<T>) => void | Promise<void>;
  requiredSymbol?: { position: "start" | "end" };
  /** `scroll` brings the first field with an error into view when a submit is refused. */
  invalidFocus?: "scroll" | "none";
  noValidate?: boolean;
  autoComplete?: "on" | "off";
  className?: string;
  children?: ReactNode;
};

export function useForm<T extends FormValues = FormValues>(): [FormInstance<T>] {
  const [store] = useState(() => new FormStore());
  const instance = useMemo<FormInstance<T>>(
    () => ({
      getFieldValue: (field) => store.getFieldValue(field),
      getFieldsValue: () => store.getFieldsValue() as Partial<T>,
      setFieldsValue: (values) => store.setValues(values),
      setFields: (fields) => store.setFields(fields),
      getFieldError: (field) => store.getFieldError(field),
      validateFields: async () => {
        const errors = store.validateAll();
        return { values: store.getFieldsValue() as Partial<T>, errors };
      },
      reset: () => store.reset(),
      store,
    }),
    [store],
  );
  return [instance];
}

const DEFAULT_REQUIRED_SYMBOL = { position: "end" } as const;

const EMPTY_SNAPSHOT = { values: {}, errors: {} };

/** Reactive read of a field's value from a form instance. */
export function useWatch(field: string, form?: FormInstance): unknown {
  const store = form?.store;
  const subscribe = store ? store.subscribe : () => () => {};
  const getSnapshot = () => store?.getSnapshot() ?? EMPTY_SNAPSHOT;
  useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
  return store?.getFieldValue(field);
}

function FormRoot<T extends FormValues = FormValues>({
  form,
  layout = "vertical",
  initialValues,
  onValuesChange,
  onSubmit,
  requiredSymbol = DEFAULT_REQUIRED_SYMBOL,
  invalidFocus = "none",
  noValidate,
  autoComplete,
  className,
  children,
}: FormProps<T>) {
  const [internalForm] = useForm<T>();
  const instance = form ?? internalForm;
  const store = instance.store;

  if (initialValues) store.init(initialValues as FormValues);

  useEffect(() => {
    // antd parity: the first argument is the CHANGED fields, the second the
    // full value set — screens treat the first argument as a patch.
    store.setOnValuesChange((values, changed) =>
      onValuesChange?.(changed as Partial<T>, values as Partial<T>),
    );
    return () => store.setOnValuesChange(undefined);
  }, [store, onValuesChange]);

  function handleSubmit(event: FormEvent<HTMLFormElement>): void {
    event.preventDefault();
    store.markSubmitted();
    const errors = store.validateAll();
    if (Object.keys(errors).length > 0) {
      if (invalidFocus === "scroll") {
        const first = Object.keys(errors)[0];
        requestAnimationFrame(() => {
          document
            .querySelector(`[data-field="${first}"]`)
            ?.scrollIntoView({ block: "center", behavior: "smooth" });
        });
      }
      return;
    }
    void onSubmit?.(store.getFieldsValue() as Partial<T>);
  }

  const settings = useMemo<FormSettings>(
    () => ({ store, layout, requiredSymbol }),
    [store, layout, requiredSymbol],
  );

  return (
    <FormContext value={settings}>
      <form
        className={clsx(styles.form, className)}
        noValidate={noValidate}
        autoComplete={autoComplete}
        onSubmit={handleSubmit}
      >
        {children}
      </form>
    </FormContext>
  );
}

export const Form = Object.assign(FormRoot, {
  useForm,
  useWatch,
  Item: FormItem,
});
