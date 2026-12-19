"use client";

import { BoardCard } from "./internal/BoardCard";
import { BoardCardOpen } from "./internal/BoardCardOpen";
import { BoardColumn } from "./internal/BoardColumn";
import { BoardRoot } from "./internal/BoardRoot";

export const Board = {
  Root: BoardRoot,
  Column: BoardColumn,
  Card: BoardCard,
  CardOpen: BoardCardOpen,
};
