export { clsx as cx } from "clsx";

type VariantMap = Record<string, readonly string[]>;

type VariantValue<T> = T extends "true" | "false" ? boolean : T;

type Variants<T extends VariantMap> = {
  [Key in keyof T]?: VariantValue<T[Key][number]> | undefined;
};

type Compound<T extends VariantMap> = Variants<T> & { className: string };

export function variantClasses<const T extends VariantMap>(
  base: string,
  variants?: T,
  defaults: Variants<T> = {},
  compounds: readonly Compound<T>[] = [],
) {
  return (selected: Variants<T> = {}): string => {
    if (!variants) return base;
    const classes = [base];
    const effective = { ...defaults };
    for (const key of Object.keys(selected) as (keyof T & string)[]) {
      if (selected[key] !== undefined) effective[key] = selected[key];
    }
    for (const [key, value] of Object.entries(effective)) {
      if (Object.hasOwn(variants, key)) classes.push(`${base}--${key}_${String(value)}`);
    }
    for (const { className, ...conditions } of compounds) {
      if (Object.entries(conditions).every(([key, value]) => effective[key] === value)) {
        classes.push(`slatepencil-${className}`);
      }
    }
    return classes.join(" ");
  };
}

export function slotClasses<const Slot extends string, const T extends VariantMap>(
  base: string,
  slots: readonly Slot[],
  variants?: T,
  defaults?: Variants<T>,
) {
  const classForSlot = slots.map(
    (slot) => [slot, variantClasses(`${base}__${slot}`, variants, defaults)] as const,
  );
  return (selected?: Variants<T>) =>
    Object.fromEntries(
      classForSlot.map(([slot, getClass]) => [slot, getClass(selected)]),
    ) as Record<Slot, string>;
}
