import { useCallback, useEffect, useRef, useState } from "react";

import { Callout, Field, Heading, Input, Tag, Text } from "@repo/ui";

import type { ScanResultDto, ScansTodayDto, ZoneDto } from "@/lib/domain/cards";
import { DENIAL_LABELS } from "@/lib/domain/cards";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { fetchScansToday, verifyCard } from "../../_lib/cards-api";

const DOOR_KEY = "cards-door";
const KEPT = 8;

interface Seen {
  at: number;
  result: ScanResultDto;
}

/**
 * The scanner. Choose the door, then scan: a handheld or desk scanner types the code into the box
 * and presses Enter, so the box stays ready for the next card. Every scan is decided by the server
 * afresh, from the card as it is now, and the answer is shown large: who the card is, so the person
 * at the door can see it is theirs, and whether it opens. The answer is never cached here.
 */
export function ScanView({
  doors,
  initialToday,
}: {
  doors: ZoneDto[];
  initialToday: ScansTodayDto;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const [door, setDoor] = useState<string | null>(doors[0]?.id ?? null);
  const [code, setCode] = useState("");
  const [result, setResult] = useState<Seen | null>(null);
  const [recent, setRecent] = useState<Seen[]>([]);
  const [today, setToday] = useState(initialToday);
  const [failure, setFailure] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const box = useRef<HTMLDivElement>(null);

  const refocus = useCallback(() => box.current?.querySelector("input")?.focus(), []);

  useEffect(() => {
    const kept = window.localStorage.getItem(DOOR_KEY);
    if (kept && doors.some((one) => one.id === kept)) setDoor(kept);
  }, [doors]);

  useEffect(() => refocus(), [refocus, door]);

  async function scan() {
    const text = code.trim();
    if (text === "" || door === null) return;
    setCode("");
    await runBusy(async () => {
      setFailure(null);
      try {
        const answer = await verifyCard({ code: text, zoneId: door });
        const seen = { at: Date.now(), result: answer };
        setResult(seen);
        setRecent((now) => [seen, ...now].slice(0, KEPT));
        setToday(await fetchScansToday());
      } catch (error) {
        setResult(null);
        setFailure(
          error instanceof Error ? error.message : "The scan did not go through. Scan again.",
        );
      }
    });
    refocus();
  }

  const granted = result?.result.granted === true;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div className={"slatepencil-px_3 slatepencil-pt_3"}>
        <Heading level={1} size="lg">
          Scan a card
        </Heading>
        <Text color="tertiary">{today.day ? formatDate(today.day) : ""}</Text>
      </div>
      <StatStrip
        stats={[
          { label: "Let in today", value: String(today.granted) },
          { label: "Turned away today", value: String(today.denied) },
          {
            label: "Withdrawn cards tried",
            value: String(today.withdrawn),
            hint: today.withdrawn > 0 ? "Worth a second look" : "None",
          },
        ]}
      />

      {doors.length === 0 ? (
        <div className={"slatepencil-p_3"}>
          <Callout
            variant="warning"
            width="full"
            title="There are no doors to scan at yet"
            description="Someone who manages the cards adds them under Doors & templates."
          />
        </div>
      ) : (
        <div
          className={
            "slatepencil-d_flex slatepencil-max-w_640px slatepencil-w_100% slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"
          }
        >
          <Field.Root>
            <Field.Label htmlFor="scan-door">This scanner is at</Field.Label>
            <OptionSelect
              id="scan-door"
              value={door}
              options={doors.map((one) => ({
                value: one.id,
                label: one.open ? one.name : `${one.name} (closed to cards)`,
              }))}
              onChange={(next) => {
                setDoor(next);
                setResult(null);
                if (next) window.localStorage.setItem(DOOR_KEY, next);
              }}
            />
          </Field.Root>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!busy) void scan();
            }}
          >
            <Field.Root>
              <Field.Label htmlFor="scan-code">Scan a card</Field.Label>
              <div ref={box}>
                <Input
                  id="scan-code"
                  value={code}
                  onValueChange={setCode}
                  disabled={busy}
                  autoComplete="off"
                  autoCapitalize="off"
                  spellCheck={false}
                  maxLength={400}
                  placeholder="Point the scanner at the card"
                />
              </div>
            </Field.Root>
          </form>

          <div aria-live="assertive" className={"slatepencil-min-h_88px"}>
            {failure ? (
              <Text color="danger" role="alert">
                {failure}
              </Text>
            ) : result ? (
              <Callout
                variant={granted ? "success" : "error"}
                width="full"
                title={
                  result.result.holder
                    ? `${result.result.holder.name}${granted ? " may come in" : " is turned away"}`
                    : granted
                      ? "May come in"
                      : "Turned away"
                }
                description={[
                  result.result.message,
                  result.result.holder
                    ? [
                        result.result.holder.kind === "student" ? terms.person.one : "Staff",
                        result.result.holder.number,
                        result.result.holder.group,
                        result.result.cardLabel,
                      ]
                        .filter(Boolean)
                        .join(" · ")
                    : "",
                ]
                  .filter(Boolean)
                  .join(" ")}
              />
            ) : (
              <Text color="tertiary">The answer for each card shows here.</Text>
            )}
          </div>

          {recent.length > 0 ? (
            <section aria-label="Scanned just now">
              <Heading level={3} size="sm">
                Just now
              </Heading>
              <ul className={"slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0"}>
                {recent.map((one, index) => (
                  <li
                    key={`${one.at}-${index}`}
                    className={
                      "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2 slatepencil-py_1"
                    }
                  >
                    <Tag color={one.result.granted ? "green" : "red"} weight="medium">
                      {one.result.granted ? "In" : "Turned away"}
                    </Tag>
                    <Text>{one.result.holder?.name ?? "Not one of our cards"}</Text>
                    {one.result.reason ? (
                      <Text color="tertiary">{DENIAL_LABELS[one.result.reason]}</Text>
                    ) : null}
                  </li>
                ))}
              </ul>
            </section>
          ) : null}
        </div>
      )}
    </div>
  );
}
