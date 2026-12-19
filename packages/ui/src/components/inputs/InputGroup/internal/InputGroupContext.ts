import { createContext } from "react";

import { type InputSize } from "../../types/InputSize";

export const InputGroupContext = createContext<{ size: InputSize } | null>(null);
