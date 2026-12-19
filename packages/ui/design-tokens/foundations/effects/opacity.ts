import { token } from "../../token";

export const OPACITY_TOKENS = {
  /** A control that cannot be used now. */
  disabled: token("0.4", { unit: "number" }),
  /** Content waiting for data. */
  loading: token("0.2", { unit: "number" }),
};
