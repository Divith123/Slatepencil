"use client";

import { useId, useState, type KeyboardEvent } from "react";

import { IconSearch } from "../../../icons";
import { ListItem } from "../../navigation/ListItem/ListItem";
import { Shortcut } from "../../typography/Shortcut/Shortcut";
import { Dialog } from "../Dialog/Dialog";

import { commandPaletteRecipe } from "./CommandPalette.classes";
import { type CommandPaletteProps } from "./types/CommandPaletteProps";
import { filterCommandPaletteGroups } from "./internal/filterCommandPaletteGroups";

const styles = commandPaletteRecipe();

export const CommandPalette = ({
  open,
  onOpenChange,
  groups,
  label = "Search",
  placeholder = "Search",
  emptyLabel = "No results",
}: CommandPaletteProps) => {
  const listId = useId();
  const [query, setQuery] = useState("");
  const [activeIndex, setActiveIndex] = useState(0);

  const visibleGroups = filterCommandPaletteGroups(groups, query);
  const visibleItems = visibleGroups.flatMap((group) => group.items);
  const activeItem = visibleItems[Math.min(activeIndex, visibleItems.length - 1)];
  const optionId = (itemId: string) => `${listId}-${itemId}`;

  const handleOpenChange = (next: boolean) => {
    if (!next) {
      setQuery("");
      setActiveIndex(0);
    }
    onOpenChange(next);
  };

  const select = (itemId: string) => {
    const item = visibleItems.find((candidate) => candidate.id === itemId);
    if (item === undefined) {
      return;
    }
    handleOpenChange(false);
    item.onSelect();
  };

  const moveTo = (index: number) => {
    const next = visibleItems[index];
    if (next === undefined) {
      return;
    }
    setActiveIndex(index);
    document.getElementById(optionId(next.id))?.scrollIntoView({ block: "nearest" });
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing || visibleItems.length === 0) {
      return;
    }
    const current = Math.min(activeIndex, visibleItems.length - 1);
    const handlers: Record<string, () => void> = {
      ArrowDown: () => moveTo((current + 1) % visibleItems.length),
      ArrowUp: () => moveTo((current - 1 + visibleItems.length) % visibleItems.length),
      Home: () => moveTo(0),
      End: () => moveTo(visibleItems.length - 1),
      Enter: () => activeItem && select(activeItem.id),
    };
    const handler = handlers[event.key];
    if (handler !== undefined) {
      event.preventDefault();
      handler();
    }
  };

  return (
    <Dialog.Root open={open} onOpenChange={handleOpenChange}>
      <Dialog.Popup
        data-foley-enter={undefined}
        data-foley-exit={undefined}
        size="md"
        className={styles.popup}
      >
        <Dialog.Title className={styles.title}>{label}</Dialog.Title>
        <div className={styles.search}>
          <IconSearch className={styles.searchIcon} aria-hidden />
          <input
            className={styles.input}
            role="combobox"
            aria-label={label}
            aria-expanded
            aria-controls={listId}
            aria-activedescendant={activeItem ? optionId(activeItem.id) : undefined}
            aria-autocomplete="list"
            autoComplete="off"
            spellCheck={false}
            placeholder={placeholder}
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setActiveIndex(0);
            }}
            onKeyDown={handleKeyDown}
          />
        </div>
        <div id={listId} className={styles.list} role="listbox" aria-label={label}>
          {visibleItems.length === 0 && <p className={styles.empty}>{emptyLabel}</p>}
          {visibleGroups.map((group) => (
            <div key={group.id} role="group" aria-label={group.label} className={styles.group}>
              <div className={styles.groupLabel} aria-hidden>
                {group.label}
              </div>
              {group.items.map((item) => {
                const Icon = item.icon;
                return (
                  <ListItem
                    key={item.id}
                    render={
                      <div
                        id={optionId(item.id)}
                        role="option"
                        aria-selected={item === activeItem}
                      />
                    }
                    focused={item === activeItem}
                    startIcon={Icon && <Icon aria-hidden />}
                    description={item.description}
                    descriptionPlacement="end"
                    onClick={() => select(item.id)}
                    onMouseMove={() => setActiveIndex(visibleItems.indexOf(item))}
                  >
                    {item.label}
                  </ListItem>
                );
              })}
            </div>
          ))}
        </div>
        <div className={styles.footer} aria-hidden>
          <div className={styles.hints}>
            <span className={styles.hint}>
              <Shortcut shortcut={["↑", "↓"]} />
              Navigate
            </span>
            <span className={styles.hint}>
              <Shortcut shortcut={["Enter"]} />
              Open
            </span>
          </div>
          <span className={styles.hint}>
            <Shortcut shortcut={["esc"]} />
            Close
          </span>
        </div>
      </Dialog.Popup>
    </Dialog.Root>
  );
};
