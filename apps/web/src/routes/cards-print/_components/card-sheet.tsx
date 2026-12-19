import { useEffect, useRef, useState } from "react";

import { InlineBanner, Text } from "@repo/ui";

import type { PrintCardDto } from "@/lib/domain/cards";

import { PrintPage } from "@/routes/_components/layout/print-sheet";
import { printCards } from "../../_workspace/cards/_lib/cards-api";
import { CardFace } from "./card-face";

/**
 * Cards on a page to print. The codes are asked for when the page opens, and the server logs who
 * printed which cards; a card that has been withdrawn cannot be printed, and the page says so
 * instead of showing a code that no longer opens anything.
 */
export function CardSheet({ ids }: { ids: string[] }) {
  const [cards, setCards] = useState<PrintCardDto[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const asked = useRef(false);

  useEffect(() => {
    // One ask per opening: asking twice would log the print twice.
    if (asked.current) return;
    asked.current = true;
    printCards(ids)
      .then(setCards)
      .catch((failure: unknown) =>
        setError(failure instanceof Error ? failure.message : "The cards could not be loaded."),
      );
  }, [ids]);

  return (
    <PrintPage
      back={{ href: "/cards", label: "Cards" }}
      autoPrint={false}
      canPrint={cards !== null}
    >
      {error ? (
        <InlineBanner status="error" layout="compact">
          {error}
        </InlineBanner>
      ) : cards === null ? (
        <Text color="secondary">Getting the cards ready…</Text>
      ) : (
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(2,_85.6mm) slatepencil-gap_4mm slatepencil-jc_center mdDown:slatepencil-grid-tc_85.6mm print:slatepencil-grid-tc_repeat(2,_85.6mm)"
          }
        >
          {cards.map((card) => (
            <CardFace key={card.id} card={card} />
          ))}
        </div>
      )}
    </PrintPage>
  );
}
