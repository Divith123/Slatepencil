import { createContext, use } from "react";

/** Which way the wizard just moved, so a step can enter from the side it was reached from. */
export type StepDirection = "forward" | "backward";

export const StepDirectionContext = createContext<StepDirection>("forward");

export const useStepDirection = () => use(StepDirectionContext);
