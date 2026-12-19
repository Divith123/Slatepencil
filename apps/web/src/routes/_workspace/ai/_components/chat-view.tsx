import { cx } from "@repo/ui/class-names";
import { useRouter } from "@/lib/nav";
import { useEffect, useLayoutEffect, useRef, useState } from "react";

import {
  Button,
  Callout,
  ChatComposer,
  ChatMessage,
  IconArrowDown,
  IconButton,
  InlineBanner,
  Text,
} from "@repo/ui";

import { fetchStatus } from "../_lib/ai-api";
import { loadChat, sendMessage, stopReply, useChatSession } from "../_lib/chat-store";
import { ChatMarkdown } from "./chat-markdown";
import { ChatSuggestions } from "./chat-suggestions";

const STICK_THRESHOLD_PX = 24;

/**
 * One conversation, or a new one when `threadId` is missing. A new chat shows the question and
 * its prompts with the box centred; once a message is sent the box settles at the bottom and
 * the messages fill the space above it.
 */
export function ChatView({ threadId }: { threadId?: string }) {
  const router = useRouter();
  const session = useChatSession(threadId);
  const [draft, setDraft] = useState("");
  const [configured, setConfigured] = useState<boolean | null>(null);
  const [sendError, setSendError] = useState<string | null>(null);
  const [atBottom, setAtBottom] = useState(true);
  const listRef = useRef<HTMLDivElement>(null);
  const stickRef = useRef(true);

  useEffect(() => {
    let isCancelled = false;
    fetchStatus()
      .then((status) => {
        if (!isCancelled) setConfigured(status.configured);
      })
      .catch(() => undefined);
    return () => {
      isCancelled = true;
    };
  }, []);

  useEffect(() => {
    if (threadId !== undefined) void loadChat(threadId);
  }, [threadId]);

  const hasMessages = session.messages.length > 0 || session.phase !== "idle";
  const isWorking = session.phase !== "idle";

  // New text keeps the list pinned to the bottom, unless the reader scrolled up to read.
  useLayoutEffect(() => {
    const list = listRef.current;
    if (list !== null && stickRef.current) list.scrollTop = list.scrollHeight;
  }, [session.messages, session.reply, session.phase]);

  const handleScroll = () => {
    const list = listRef.current;
    if (list === null) return;
    const gap = list.scrollHeight - list.scrollTop - list.clientHeight;
    stickRef.current = gap < STICK_THRESHOLD_PX;
    setAtBottom(stickRef.current);
  };

  const scrollToBottom = () => {
    const list = listRef.current;
    if (list === null) return;
    stickRef.current = true;
    list.scrollTo({ top: list.scrollHeight, behavior: "smooth" });
  };

  const submit = async (text: string) => {
    const content = text.trim();
    if (content === "" || isWorking || configured === false) return;
    setDraft("");
    setSendError(null);
    try {
      await sendMessage(threadId, content, (id) => router.replace(`/ai/${id}`));
    } catch (error) {
      setDraft(content);
      setSendError(error instanceof Error ? error.message : "Something went wrong. Try again.");
    }
  };

  const pickSuggestion = (prompt: string, mode: "send" | "prefill") => {
    if (mode === "send") void submit(prompt);
    else setDraft(prompt);
  };

  if (session.missing) {
    return (
      <div
        className={
          "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ai_center slatepencil-jc_center slatepencil-gap_4 slatepencil-p_6"
        }
      >
        <Text color="secondary">This conversation is no longer available.</Text>
        <Button href="/ai">New chat</Button>
      </div>
    );
  }

  const spacerClass = cx(
    "slatepencil-trs-prop_flex-grow slatepencil-trs-tmf_inoutBold slatepencil-trs-dur_long",
    hasMessages ? "slatepencil-flex-g_0" : "slatepencil-flex-g_1",
  );

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div className={spacerClass} />

      {hasMessages ? (
        <div
          className={
            "slatepencil-pos_relative slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column"
          }
        >
          <div
            ref={listRef}
            onScroll={handleScroll}
            className={"slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto"}
          >
            <div
              className={
                "slatepencil-mx_auto slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_768px slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_4"
              }
            >
              {session.messages.map((message) => (
                <ChatMessage key={message.id} author={message.role}>
                  {message.role === "user" ? (
                    message.content
                  ) : (
                    <ChatMarkdown>{message.content}</ChatMarkdown>
                  )}
                </ChatMessage>
              ))}
              {session.phase === "streaming" ? (
                <ChatMessage author="assistant">
                  <ChatMarkdown>{session.reply}</ChatMarkdown>
                </ChatMessage>
              ) : null}
              {session.phase === "waiting" ? <ChatMessage author="assistant" pending /> : null}
              {session.error ? (
                <Callout variant="error" title={session.error} width="full" />
              ) : null}
            </div>
          </div>
          {atBottom ? null : (
            <div
              className={
                "slatepencil-pointer-events_none slatepencil-pos_absolute slatepencil-inset-x_0 slatepencil-bottom_3 slatepencil-d_flex slatepencil-jc_center"
              }
            >
              <IconButton
                className={"slatepencil-pointer-events_auto"}
                variant="outline"
                shape="round"
                elevation="raised"
                aria-label="Scroll to bottom"
                onClick={scrollToBottom}
              >
                <IconArrowDown />
              </IconButton>
            </div>
          )}
        </div>
      ) : (
        <div
          className={
            "slatepencil-mx_auto slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_768px slatepencil-flex-d_column"
          }
        >
          <ChatSuggestions onPick={pickSuggestion} />
          {sendError ? (
            <div className={"slatepencil-px_3"}>
              <Callout variant="error" title={sendError} width="full" />
            </div>
          ) : null}
        </div>
      )}

      <div
        className={
          "slatepencil-mx_auto slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_768px slatepencil-flex-sh_0 slatepencil-flex-d_column slatepencil-ai_flex-end slatepencil-gap_2 slatepencil-px_3 slatepencil-py_3 mdDown:slatepencil-pb_0"
        }
      >
        {configured === false ? (
          <InlineBanner placement="embedded" status="error">
            No AI provider is configured on this instance.
          </InlineBanner>
        ) : null}
        <ChatComposer
          aria-label="Message"
          placeholder="Ask anything"
          focus="mount"
          value={draft}
          onValueChange={setDraft}
          sendDisabled={configured === false || isWorking}
          streaming={isWorking}
          onSubmit={() => void submit(draft)}
          onStop={() => threadId !== undefined && stopReply(threadId)}
        />
      </div>

      <div className={spacerClass} />
    </div>
  );
}
