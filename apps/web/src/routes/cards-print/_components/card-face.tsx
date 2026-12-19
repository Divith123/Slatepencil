import { QRCode } from "react-qr-code";

import { Heading, Text } from "@repo/ui";

import { longDate } from "@/lib/domain/certificates";
import type { PrintCardDto } from "@/lib/domain/cards";

import { useTerms } from "@/lib/institution/terms-context";

/**
 * One card, at the size of a bank card (85.6 by 54 mm): the institution and its colour across the
 * top, the holder's name, number and group, the last day it is good, and the QR code a scanner
 * reads. The code holds only the card's id and a signature, nothing about the holder, so a card
 * photographed in a corridor shows no one's details and opens nothing once it is withdrawn.
 */
export function CardFace({ card }: { card: PrintCardDto }) {
  const terms = useTerms();
  return (
    <article
      aria-label={`${card.label}, ${card.holderName}`}
      className={
        "slatepencil-d_flex slatepencil-w_85.6mm slatepencil-h_54mm slatepencil-flex-d_column slatepencil-ov_hidden slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.medium slatepencil-bg-c_background.primary slatepencil-break-inside_avoid"
      }
    >
      <header
        style={{ backgroundColor: `var(--t-color-${card.accent}9)` }}
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1.5 slatepencil-c_font.color.inverted"
        }
      >
        <Text weight="medium" color="inverted" className={"slatepencil-min-w_0px"}>
          {card.institution}
        </Text>
        <Text color="inverted">{card.holderKind === "student" ? terms.person.one : "Staff"}</Text>
      </header>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex_1 slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3 slatepencil-px_3 slatepencil-min-h_0px"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
          }
        >
          <Heading level={2} size="sm">
            {card.holderName}
          </Heading>
          {card.holderNumber ? <Text color="secondary">{card.holderNumber}</Text> : null}
          {card.holderGroup ? <Text color="secondary">{card.holderGroup}</Text> : null}
          <Text color="tertiary">{`Valid until ${longDate(card.validUntil)}`}</Text>
        </div>
        <div className={"slatepencil-bg-c_background.primary slatepencil-p_1"}>
          <QRCode value={card.payload} size={84} level="M" aria-label={`Code of ${card.label}`} />
        </div>
      </div>
      <footer
        className={
          "slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-pb_1.5"
        }
      >
        <Text color="tertiary" className={"slatepencil-min-w_0px"}>
          {card.footer}
        </Text>
        <Text color="tertiary" weight="medium">
          {card.label}
        </Text>
      </footer>
    </article>
  );
}
