"use client";

import { clsx } from "clsx";
import { useEffect, useLayoutEffect, useRef, type KeyboardEvent } from "react";

import { IconArrowUp, IconStop } from "../../../icons";
import { IconButton } from "../../actions/IconButton/IconButton";

import { chatComposerRecipe } from "./ChatComposer.classes";
import { type ChatComposerProps } from "./types/ChatComposerProps";

const styles = chatComposerRecipe();

const MAX_EDITOR_HEIGHT_PX = 320;

export const ChatComposer = ({
  value,
  onValueChange,
  onSubmit,
  onStop,
  streaming = false,
  actions,
  sendDisabled = false,
  focus = "none",
  sendLabel = "Send message",
  stopLabel = "Stop response",
  disabled = false,
  className,
  ...props
}: ChatComposerProps) => {
  const editorRef = useRef<HTMLTextAreaElement>(null);
  const canSend = !disabled && !sendDisabled && value.trim() !== "";

  useEffect(() => {
    if (focus === "mount") {
      editorRef.current?.focus();
    }
  }, [focus]);

  // The editor grows with its text up to a cap, then scrolls.
  useLayoutEffect(() => {
    const editor = editorRef.current;
    if (editor === null) {
      return;
    }
    editor.style.blockSize = "auto";
    editor.style.blockSize = `${Math.min(editor.scrollHeight, MAX_EDITOR_HEIGHT_PX)}px`;
  }, [value]);

  const handleKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) {
      return;
    }
    event.preventDefault();
    if (canSend && !streaming) {
      onSubmit();
    }
  };

  return (
    <div className={clsx(styles.box, className)} data-disabled={disabled || undefined}>
      <textarea
        {...props}
        ref={editorRef}
        className={styles.editor}
        rows={1}
        value={value}
        disabled={disabled}
        onChange={(event) => onValueChange(event.target.value)}
        onKeyDown={handleKeyDown}
      />
      <div className={styles.row}>
        <div className={styles.actions}>{actions}</div>
        {streaming ? (
          <IconButton
            variant="solid"
            color="accent"
            shape="round"
            size="sm"
            aria-label={stopLabel}
            onClick={onStop}
          >
            <IconStop />
          </IconButton>
        ) : (
          <IconButton
            variant="solid"
            color="accent"
            shape="round"
            size="sm"
            aria-label={sendLabel}
            disabled={!canSend}
            onClick={onSubmit}
          >
            <IconArrowUp />
          </IconButton>
        )}
      </div>
    </div>
  );
};
