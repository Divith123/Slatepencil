import { type CommandPaletteGroup } from "../types/CommandPaletteGroup";

/** Keeps the items that contain every word of the query, and drops groups left empty. */
export const filterCommandPaletteGroups = (
  groups: readonly CommandPaletteGroup[],
  query: string,
): CommandPaletteGroup[] => {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);

  return groups
    .map((group) => ({
      ...group,
      items: group.items.filter((item) => {
        const haystack = [item.label, item.description, ...(item.keywords ?? [])]
          .join(" ")
          .toLowerCase();
        return words.every((word) => haystack.includes(word));
      }),
    }))
    .filter((group) => group.items.length > 0);
};
