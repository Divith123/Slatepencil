import { IconSort, ViewBarPicker } from "@repo/ui";

/** The view bar's Sort button: the same orders the column headings offer, in one list. */
export function SortPicker({
  options,
  value,
  defaultValue,
  onChange,
}: {
  options: readonly { id: string; label: string }[];
  value: string;
  /** The order when none was chosen; the button only lights up for another one. */
  defaultValue: string;
  onChange: (next: string) => void;
}) {
  return (
    <ViewBarPicker
      label="Sort"
      title="Sort"
      icon={<IconSort size="var(--t-icon-size-md)" />}
      options={options}
      value={value}
      active={value !== defaultValue}
      onValueChange={onChange}
    />
  );
}
