"use client";

import { NumberField } from "@base-ui/react/number-field";
import { useControlled } from "@base-ui/utils/useControlled";
import { useValueAsRef } from "@base-ui/utils/useValueAsRef";
import { clsx } from "clsx";

import { IconMinus, IconPlus } from "../../../icons";
import { Button } from "../../actions/Button/Button";
import { inputRecipe } from "../Input/Input.classes";
import { mergeClassNames } from "../../../utilities/styling/mergeClassNames";

import { NUMBER_STEPPER_FORMAT } from "./internal/constants/NumberStepperFormat";
import { isBlurRoundingOfCurrentValue } from "./internal/utils/isBlurRoundingOfCurrentValue";
import { numberStepperRecipe } from "./NumberStepper.classes";
import { type NumberStepperProps } from "./types/NumberStepperProps";

const styles = numberStepperRecipe();

const inputStyles = inputRecipe();

export const NumberStepper = ({
  value,
  defaultValue,
  onValueChange,
  allowOutOfRange = false,
  min,
  max,
  step = 1,
  size = "sm",
  disabled,
  readOnly,
  required,
  name,
  form,
  id,
  controls = "buttons",
  decrementLabel = "Decrease value",
  incrementLabel = "Increase value",
  className,
  ...props
}: NumberStepperProps) => {
  const [resolvedValue, setResolvedValue] = useControlled({
    controlled: value,
    default: defaultValue ?? null,
    name: "NumberStepper",
    state: "value",
  });
  const currentValueRef = useValueAsRef(resolvedValue);

  const handleValueChange: NonNullable<NumberField.Root.Props["onValueChange"]> = (
    nextValue,
    eventDetails,
  ) => {
    if (nextValue === currentValueRef.current) {
      return;
    }

    const isRoundingOnlyBlurChange = isBlurRoundingOfCurrentValue({
      nextValue,
      currentValue: currentValueRef.current,
      reason: eventDetails.reason,
    });

    if (isRoundingOnlyBlurChange) {
      eventDetails.cancel();
      return;
    }

    onValueChange?.(nextValue, eventDetails);

    if (eventDetails.isCanceled) {
      return;
    }

    currentValueRef.current = nextValue;
    setResolvedValue(nextValue);
  };

  return (
    <NumberField.Root
      value={resolvedValue}
      onValueChange={handleValueChange}
      min={min}
      max={max}
      allowOutOfRange={allowOutOfRange}
      step={step}
      smallStep={step}
      largeStep={step}
      disabled={disabled}
      readOnly={readOnly}
      required={required}
      name={name}
      form={form}
      id={id}
      format={NUMBER_STEPPER_FORMAT}
      className={styles.root}
    >
      {controls === "buttons" && (
        <NumberField.Decrement
          aria-label={decrementLabel}
          render={
            <Button
              type="button"
              size={size}
              className={styles.button}
              startIcon={
                <span className={styles.icon}>
                  <IconMinus />
                </span>
              }
            />
          }
        />
      )}
      <NumberField.Input
        {...props}
        form={form}
        className={mergeClassNames(
          clsx(inputStyles.input, inputStyles[size], styles.valueInput),
          className,
        )}
      />
      {controls === "buttons" && (
        <NumberField.Increment
          aria-label={incrementLabel}
          render={
            <Button
              type="button"
              size={size}
              className={styles.button}
              startIcon={
                <span className={styles.icon}>
                  <IconPlus />
                </span>
              }
            />
          }
        />
      )}
    </NumberField.Root>
  );
};
