/** What a control that picks one of a few options takes. */
export type ChoiceProps<Value extends string> = {
  label: string;
  options: readonly { value: Value; label: string; count?: number }[];
  value: Value;
  onChange: (value: Value) => void;
};
