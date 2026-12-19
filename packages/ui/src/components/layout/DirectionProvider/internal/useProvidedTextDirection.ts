import { use } from "react";

import { TextDirectionContext } from "./TextDirectionContext";

export const useProvidedTextDirection = () => use(TextDirectionContext);
