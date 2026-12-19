import { useRef, type ComponentType, type ReactNode } from "react";
import { createPortal } from "react-dom";

import {
  Board,
  Dropdown,
  IconArrowRight,
  IconDotsVertical,
  IconPlus,
  LightIconButton,
  Text,
} from "@repo/ui";

import { EndSentinel } from "../lists/states/end-sentinel";
import { useBoardDrag } from "./use-board-drag";

/** One column of the board: what it is called, how many records it holds and the ones loaded. */
export interface BoardColumnModel<T> {
  id: string;
  title: string;
  /** What stands before the name: usually a coloured tag with the title in it. */
  header: ReactNode;
  /** How many records the column holds, whether or not they are all loaded. */
  count: number;
  items: readonly T[];
  hasMore: boolean;
  loading: boolean;
  /** Whether a new record can be started in this column. */
  addable?: boolean;
}

/** Where a card can be sent from its menu. */
export interface MoveTarget {
  id: string;
  label: string;
}

/**
 * Records in columns, carried from one column to another. Carrying works with a mouse, a finger
 * and a pen; the menu on each card does the same for the keyboard. What a move means, and whether a
 * column accepts a card, is the caller's: `canDrop` answers `null` for yes and the reason for no,
 * and `onMove` is told when a card is dropped in, or chosen from the menu.
 */
export function RecordBoard<T>({
  label,
  columns,
  itemId,
  itemName,
  content: Content,
  onOpen,
  canDrop,
  onMove,
  moveTargets,
  onAdd,
  addLabel,
  onLoadMore,
  emptyText,
  movable = true,
}: {
  label: string;
  columns: readonly BoardColumnModel<T>[];
  itemId: (item: T) => string;
  /** Names a card for assistive technology and for the menu. */
  itemName: (item: T) => string;
  /** What a card says. It sits inside a button, so it is made of inline parts. */
  content: ComponentType<{ item: T }>;
  onOpen: (item: T) => void;
  canDrop: (item: T, from: string, to: string) => string | null;
  onMove: (item: T, from: string, to: string) => void;
  moveTargets: (item: T, from: string) => readonly MoveTarget[];
  onAdd?: (columnId: string) => void;
  addLabel: (columnTitle: string) => string;
  onLoadMore: (columnId: string) => void;
  emptyText: (column: BoardColumnModel<T>) => string;
  /** Whether cards can be moved at all; a person who may only look still sees the board. */
  movable?: boolean;
}) {
  const rootRef = useRef<HTMLDivElement>(null);
  const byId = new Map(
    columns.flatMap((column) => column.items.map((item) => [itemId(item), item] as const)),
  );

  const { carry, grab } = useBoardDrag({
    rootRef,
    canDrop: (id, from, to) => {
      const item = byId.get(id);
      return item === undefined ? "That card is no longer here." : canDrop(item, from, to);
    },
    onDrop: (id, from, to) => {
      const item = byId.get(id);
      if (item !== undefined) onMove(item, from, to);
    },
  });
  const carried = carry ? byId.get(carry.id) : undefined;

  return (
    <>
      <Board.Root
        ref={rootRef}
        aria-label={label}
        className={
          "slatepencil-min-h_0px slatepencil-flex_1 slatepencil---board-column-width_min(272px,_82vw)"
        }
      >
        {columns.map((column) => {
          const over = carry?.over === column.id && carry.over !== carry.from;
          return (
            <Board.Column
              key={column.id}
              data-board-column={column.id}
              aria-label={`${column.title}, ${column.count}`}
              header={column.header}
              actions={
                onAdd && column.addable ? (
                  <LightIconButton
                    size="sm"
                    emphasis="subtle"
                    aria-label={addLabel(column.title)}
                    onClick={() => onAdd(column.id)}
                  >
                    <IconPlus />
                  </LightIconButton>
                ) : undefined
              }
              dropTarget={over && carry?.refusal === null}
              dropRefused={over && carry?.refusal !== null}
              footer={
                column.loading ? (
                  <Text color="tertiary" aria-live="polite">
                    Loading…
                  </Text>
                ) : undefined
              }
            >
              {over && carry?.refusal ? (
                <Text color="danger" role="alert">
                  {carry.refusal}
                </Text>
              ) : null}
              {column.items.length === 0 && !column.loading ? (
                <Text color="tertiary" className={"slatepencil-px_1 slatepencil-py_2"}>
                  {emptyText(column)}
                </Text>
              ) : null}
              {column.items.map((item) => {
                const id = itemId(item);
                const targets = movable ? moveTargets(item, column.id) : [];
                return (
                  <Board.Card
                    key={id}
                    interactive
                    dragging={carry?.id === id}
                    className={"slatepencil-pos_relative slatepencil-tch-a_manipulation"}
                    {...(movable ? grab(id, column.id) : {})}
                  >
                    <Board.CardOpen aria-label={itemName(item)} onClick={() => onOpen(item)}>
                      <Content item={item} />
                    </Board.CardOpen>
                    {targets.length > 0 ? (
                      <div
                        className={"slatepencil-pos_absolute slatepencil-top_1 slatepencil-right_1"}
                        data-no-drag
                      >
                        <Dropdown.Root type="menu">
                          <Dropdown.Trigger
                            render={
                              <LightIconButton
                                size="sm"
                                emphasis="subtle"
                                aria-label={`Move ${itemName(item)}`}
                              >
                                <IconDotsVertical />
                              </LightIconButton>
                            }
                          />
                          <Dropdown.Content align="end">
                            <Dropdown.Section>
                              {targets.map((target) => (
                                <Dropdown.ActionItem
                                  key={target.id}
                                  onClick={() => onMove(item, column.id, target.id)}
                                >
                                  <IconArrowRight size="var(--t-icon-size-sm)" aria-hidden />
                                  {target.label}
                                </Dropdown.ActionItem>
                              ))}
                            </Dropdown.Section>
                          </Dropdown.Content>
                        </Dropdown.Root>
                      </div>
                    ) : null}
                  </Board.Card>
                );
              })}
              <EndSentinel
                active={column.hasMore && !column.loading}
                version={column.items.length}
                onReach={() => onLoadMore(column.id)}
              />
            </Board.Column>
          );
        })}
      </Board.Root>
      {carry && carried !== undefined
        ? createPortal(
            <Board.Card
              floating
              aria-hidden
              className={"slatepencil-pos_fixed slatepencil-z_50"}
              style={{ left: carry.left, top: carry.top, width: carry.width }}
            >
              <Content item={carried} />
            </Board.Card>,
            document.body,
          )
        : null}
    </>
  );
}
