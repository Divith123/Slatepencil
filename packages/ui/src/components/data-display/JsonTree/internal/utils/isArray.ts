import { isArray as _isArray } from "../../../../../utilities/guards/guards";

export const isArray = (value: unknown): value is unknown[] | readonly unknown[] => _isArray(value);
