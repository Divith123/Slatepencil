/** The first value of a search parameter, or undefined when absent or empty. */
export function str(value: unknown): string | undefined {
  const first = Array.isArray(value) ? value[0] : value;
  return typeof first === "string" && first !== "" ? first : undefined;
}
