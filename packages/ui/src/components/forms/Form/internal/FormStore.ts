export type FormRule = {
  required?: boolean;
  min?: number;
  max?: number;
  match?: RegExp;
  validator?: (value: unknown, values: Record<string, unknown>) => string | undefined;
  message?: string;
};

export type FormValues = Record<string, unknown>;

export type FormSnapshot = {
  values: FormValues;
  errors: Record<string, string>;
};

type FieldMeta = { rules: FormRule[] };

function isEmpty(value: unknown): boolean {
  return (
    value === undefined ||
    value === null ||
    value === "" ||
    (Array.isArray(value) && value.length === 0)
  );
}

function defaultMessage(rule: FormRule): string {
  if (rule.required) return "This field is required.";
  if (rule.match) return "Enter a valid value.";
  if (rule.min !== undefined) return `Must be at least ${rule.min} characters.`;
  if (rule.max !== undefined) return `Must be at most ${rule.max} characters.`;
  return "Enter a valid value.";
}

function validateValue(value: unknown, rules: FormRule[], values: FormValues): string | undefined {
  for (const rule of rules) {
    if (rule.required && isEmpty(value)) return rule.message ?? defaultMessage(rule);
    if (isEmpty(value)) continue;
    if (rule.min !== undefined && String(value).length < rule.min) {
      return rule.message ?? defaultMessage(rule);
    }
    if (rule.max !== undefined && String(value).length > rule.max) {
      return rule.message ?? defaultMessage(rule);
    }
    if (rule.match && !rule.match.test(String(value))) {
      return rule.message ?? defaultMessage(rule);
    }
    if (rule.validator) {
      const problem = rule.validator(value, values);
      if (problem) return rule.message ? rule.message : problem;
    }
  }
  return undefined;
}

/**
 * Plain subscribable form store. Components read it through
 * useSyncExternalStore, so identity-stable snapshots matter.
 */
export class FormStore {
  private state: FormSnapshot = { values: {}, errors: {} };
  private snapshot: FormSnapshot = this.state;
  private listeners = new Set<() => void>();
  private meta = new Map<string, FieldMeta>();
  private order: string[] = [];
  initialized = false;
  submitted = false;
  private onValuesChange?: (values: FormValues, changed: FormValues) => void;

  /** Registration lives behind a method so component scopes never assign to it. */
  setOnValuesChange(
    handler: ((values: FormValues, changed: FormValues) => void) | undefined,
  ): void {
    this.onValuesChange = handler;
  }

  markSubmitted(): void {
    this.submitted = true;
  }

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  getSnapshot = (): FormSnapshot => this.snapshot;

  private commit(next: FormSnapshot): void {
    this.write(next);
    for (const listener of this.listeners) listener();
  }

  /**
   * Changes the snapshot without telling subscribers. For starting values filled in while a form
   * renders: notifying then would update other components in the middle of a render, and
   * `useSyncExternalStore` re-reads the snapshot at commit anyway.
   */
  private write(next: FormSnapshot): void {
    this.state = next;
    this.snapshot = next;
  }

  private patch(partial: Partial<FormSnapshot>): void {
    this.commit({ ...this.state, ...partial });
  }

  init(initialValues: FormValues): void {
    if (this.initialized) return;
    this.initialized = true;
    this.write({ ...this.state, values: { ...initialValues } });
  }

  has(field: string): boolean {
    return Object.prototype.hasOwnProperty.call(this.state.values, field);
  }

  seed(field: string, value: unknown): void {
    if (this.has(field)) return;
    this.write({ ...this.state, values: { ...this.state.values, [field]: value } });
  }

  getFieldValue(field: string): unknown {
    return this.state.values[field];
  }

  getFieldsValue(): FormValues {
    return { ...this.state.values };
  }

  getFieldError(field: string): string[] {
    const error = this.state.errors[field];
    return error ? [error] : [];
  }

  setValue(field: string, value: unknown): void {
    const values = { ...this.state.values, [field]: value };
    const meta = this.meta.get(field);
    const error = meta ? validateValue(value, meta.rules, values) : undefined;
    const errors = { ...this.state.errors };
    if (error) errors[field] = error;
    else delete errors[field];
    this.patch({ values, errors });
    this.onValuesChange?.(values, { [field]: value });
  }

  setValues(partial: FormValues): void {
    this.patch({ values: { ...this.state.values, ...partial } });
  }

  setFields(fields: Record<string, { error?: { message: string }; value?: unknown }>): void {
    const values = { ...this.state.values };
    const errors = { ...this.state.errors };
    for (const [field, entry] of Object.entries(fields)) {
      if (entry.value !== undefined) values[field] = entry.value;
      if (entry.error) errors[field] = entry.error.message;
      else delete errors[field];
    }
    this.patch({ values, errors });
  }

  setRules(field: string, rules: FormRule[]): void {
    const known = this.meta.has(field);
    this.meta.set(field, { rules });
    if (!known) this.order.push(field);
  }

  unregister(field: string): void {
    this.meta.delete(field);
    this.order = this.order.filter((name) => name !== field);
  }

  validateAll(): Record<string, string> {
    const errors: Record<string, string> = {};
    for (const field of this.order) {
      const meta = this.meta.get(field);
      if (!meta) continue;
      const error = validateValue(this.state.values[field], meta.rules, this.state.values);
      if (error) errors[field] = error;
    }
    this.patch({ errors });
    return errors;
  }

  reset(): void {
    this.initialized = false;
    this.submitted = false;
    this.patch({ values: {}, errors: {} });
  }
}
