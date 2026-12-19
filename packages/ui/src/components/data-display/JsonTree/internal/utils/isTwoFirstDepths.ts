import { type ShouldExpandNodeInitiallyProps } from "../../types/ShouldExpandNodeInitiallyProps";

export const isTwoFirstDepths = ({ depth }: ShouldExpandNodeInitiallyProps) => depth <= 1;
