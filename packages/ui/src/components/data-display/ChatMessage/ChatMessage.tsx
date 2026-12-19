"use client";

import { clsx } from "clsx";

import { IconDotsVertical } from "../../../icons";

import { chatMessageRecipe } from "./ChatMessage.classes";
import { type ChatMessageProps } from "./types/ChatMessageProps";

const styles = chatMessageRecipe();

export const ChatMessage = ({
  author,
  pending = false,
  className,
  children,
  ...props
}: ChatMessageProps) => (
  <div {...props} className={clsx(styles.root, className)} data-author={author}>
    {pending ? (
      <span className={styles.pending} role="status" aria-label="Writing a reply">
        <IconDotsVertical className={styles.pendingIcon} size="var(--t-icon-size-xl)" aria-hidden />
      </span>
    ) : (
      <div className={styles.text}>{children}</div>
    )}
  </div>
);
