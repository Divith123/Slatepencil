import { useState } from "react";

import { QUESTION_LIMITS } from "@/lib/domain/questions";
import { Chip, IconX, Input, Text } from "@repo/ui";

/**
 * The tags of a question: typed one at a time and added with Enter or a comma, each shown as a chip
 * that takes itself off. They are kept lower case and once each, up to eight.
 */
export function TagField({
  id,
  tags,
  disabled = false,
  onAdd,
  onRemove,
}: {
  id: string;
  tags: readonly string[];
  disabled?: boolean;
  onAdd: (tag: string) => void;
  onRemove: (tag: string) => void;
}) {
  const [typed, setTyped] = useState("");
  const full = tags.length >= QUESTION_LIMITS.tags;

  function commit() {
    if (typed.trim() !== "") onAdd(typed);
    setTyped("");
  }

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
      <Input
        id={id}
        value={typed}
        disabled={disabled || full}
        maxLength={QUESTION_LIMITS.tag}
        placeholder={full ? "That is the most tags" : "Type a tag and press Enter"}
        onValueChange={(next) => {
          if (next.endsWith(",")) {
            onAdd(next.slice(0, -1));
            setTyped("");
          } else {
            setTyped(next);
          }
        }}
        onKeyDown={(event) => {
          if (event.nativeEvent.isComposing || event.nativeEvent.keyCode === 229) return;
          if (event.key === "Enter") {
            event.preventDefault();
            commit();
          }
        }}
        onBlur={commit}
      />
      {tags.length > 0 ? (
        <ul
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1.5 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
          }
        >
          {tags.map((tag) => (
            <li key={tag}>
              <Chip
                variant="soft"
                disabled={disabled}
                aria-label={`Remove the tag ${tag}`}
                endElement={<IconX size={12} />}
                onClick={() => onRemove(tag)}
              >
                {tag}
              </Chip>
            </li>
          ))}
        </ul>
      ) : (
        <Text color="tertiary">
          Tags let a blueprint draw questions on one topic. Add the topics this one covers.
        </Text>
      )}
    </div>
  );
}
