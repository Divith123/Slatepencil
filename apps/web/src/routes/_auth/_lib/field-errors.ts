import { useState } from "react";

export type FieldErrors<K extends string> = Partial<Record<K, string>>;

function clearFieldError<K extends string>(prev: FieldErrors<K>, field: K): FieldErrors<K> {
  if (!prev[field]) return prev;
  return { ...prev, [field]: undefined };
}

export function useFieldErrors<K extends string>() {
  const [errors, setErrors] = useState<FieldErrors<K>>({});

  return {
    setErrors,
    errorFor: (field: K): string | null => errors[field] ?? null,
    clearError: (field: K) => setErrors((prev) => clearFieldError(prev, field)),
  };
}
