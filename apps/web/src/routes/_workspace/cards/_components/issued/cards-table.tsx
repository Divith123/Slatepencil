import { useMemo } from "react";

import { IconCalendar, IconIdCard, IconKey, IconTag, IconUser, Text } from "@repo/ui";

import type { CredentialDto } from "@/lib/domain/cards";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { CardStateTag } from "./state-tag";

/** The cards as a table: the number on the card, whose it is, how long it is good, and where it stands. */
export function CardsTable({
  cards,
  total,
  pending,
  openId,
  onOpen,
  onEndReached,
}: {
  cards: CredentialDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<CredentialDto>[]>(
    () => [
      {
        id: "label",
        label: "Card",
        icon: <IconIdCard />,
        width: 120,
        primary: true,
        render: (card) => <Text weight="medium">{card.label}</Text>,
      },
      {
        id: "holder",
        label: "Held by",
        icon: <IconUser />,
        width: 210,
        render: (card) => <Text>{card.holderName}</Text>,
      },
      {
        id: "kind",
        label: "Kind",
        icon: <IconTag />,
        width: 110,
        tone: "secondary",
        render: (card) => (
          <Text color="secondary">
            {card.holderKind === "student" ? terms.person.one : "Staff"}
          </Text>
        ),
      },
      {
        id: "number",
        label: "Number",
        icon: <IconTag />,
        width: 120,
        tone: "secondary",
        render: (card) => <Text color="secondary">{card.holderNumber || "—"}</Text>,
      },
      {
        id: "group",
        label: "Group",
        icon: <IconTag />,
        width: 150,
        tone: "secondary",
        render: (card) => <Text color="secondary">{card.holderGroup || "—"}</Text>,
      },
      {
        id: "until",
        label: "Good until",
        icon: <IconCalendar />,
        width: 130,
        render: (card) => <Text>{formatDate(card.validUntil)}</Text>,
      },
      {
        id: "zones",
        label: "Opens",
        icon: <IconKey />,
        width: 90,
        render: (card) => (
          <Text>{card.access.length === 0 ? "Nothing" : String(card.access.length)}</Text>
        ),
      },
      {
        id: "state",
        label: "Now",
        icon: <IconTag />,
        width: 130,
        render: (card) => <CardStateTag state={card.state} />,
      },
    ],
    [terms, formatDate],
  );

  return (
    <DataGrid
      label="Cards"
      storageKey="cards-list"
      columns={columns}
      rows={cards}
      rowName={(card) => `${card.label}, ${card.holderName}`}
      openId={openId}
      onOpen={onOpen}
      onEndReached={onEndReached}
      pending={pending}
      total={total}
      noun={total === 1 ? "card" : "cards"}
    />
  );
}
