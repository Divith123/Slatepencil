import { useCallback, useMemo, useRef, useState } from "react";

import { Heading, Text } from "@repo/ui";

import type { CanteenTodayDto, ItemDto, OrderResultDto, PupilDto } from "@/lib/domain/canteen";

import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useMoney } from "@/lib/format/currency-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { useBusy } from "@/lib/ui/busy";
import { basketLines, priceBasket, withQty, type Basket } from "../../_lib/basket";
import { fetchMenuToday, fetchToday, findPupils, placeOrder } from "../../_lib/canteen-api";
import { BasketPanel } from "./basket-panel";
import { MenuList } from "./menu-list";
import { OrderOutcome } from "./order-outcome";
import { PupilCard } from "./pupil-card";
import { PupilSearch } from "./pupil-search";
import { TopupDialog } from "../wallets/topup-dialog";

/**
 * The till. Find who is at the counter, add what they are buying, take the payment from their
 * wallet. The server decides every sale: it checks the diet on record, the balance, the daily
 * limit and the stock again, and this screen only shows what it said. The id sent with an order
 * stays the same until it is paid, so a retry after a dropped connection is never a second charge.
 */
export function CounterView({
  initialMenu,
  initialToday,
  canWrite,
}: {
  initialMenu: { day: string; items: ItemDto[] };
  initialToday: CanteenTodayDto;
  canWrite: boolean;
}) {
  const terms = useTerms();
  const money = useMoney();
  const formatDate = useFormatDate();
  const [items, setItems] = useState(initialMenu.items);
  const [figures, setFigures] = useState(initialToday);
  const [pupil, setPupil] = useState<PupilDto | null>(null);
  const [basket, setBasket] = useState<Basket>({});
  const [result, setResult] = useState<OrderResultDto | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const [busy, runBusy] = useBusy();
  const requestId = useRef(crypto.randomUUID());

  const priced = useMemo(
    () => priceBasket(basket, items, pupil ?? { coveredToday: [] }, initialMenu.day),
    [basket, items, pupil, initialMenu.day],
  );

  const refreshAround = useCallback(async (current: PupilDto) => {
    const [menu, today, pupils] = await Promise.all([
      fetchMenuToday(),
      fetchToday(),
      findPupils(current.admissionNumber || current.name),
    ]);
    setItems(menu.items);
    setFigures(today);
    const again = pupils.find((one) => one.studentId === current.studentId);
    if (again) setPupil(again);
  }, []);

  function choose(next: PupilDto | null) {
    setPupil(next);
    setBasket({});
    setResult(null);
    setFailure(null);
    requestId.current = crypto.randomUUID();
  }

  async function pay() {
    if (!pupil) return;
    const current = pupil;
    await runBusy(async () => {
      setFailure(null);
      try {
        const answer = await placeOrder({
          studentId: current.studentId,
          lines: basketLines(basket, items).map((line) => ({ itemId: line.itemId, qty: line.qty })),
          clientRequestId: requestId.current,
        });
        setResult(answer);
        if (answer.outcome === "paid") {
          setBasket({});
          requestId.current = crypto.randomUUID();
        }
        await refreshAround(current);
      } catch (error) {
        setFailure(
          error instanceof Error ? error.message : "The order did not go through. Try again.",
        );
      }
    });
  }

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
      }
    >
      <div className={"slatepencil-px_3 slatepencil-pt_3"}>
        <Heading level={1} size="lg">
          {terms.modules.meals}
        </Heading>
        <Text color="tertiary">{figures.day ? formatDate(figures.day) : ""}</Text>
      </div>
      <StatStrip
        stats={[
          { label: "Orders today", value: String(figures.orders) },
          { label: "Taken today", value: money(figures.takings), hint: "Refunds left out" },
          { label: "Added to wallets", value: money(figures.topups) },
          {
            label: "Sales refused",
            value: String(figures.blocked),
            hint: "Dishes that did not suit",
          },
        ]}
      />

      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_minmax(0,_2fr)_minmax(0,_3fr) slatepencil-gap_4 slatepencil-p_3 slatepencil-ai_start mdDown:slatepencil-grid-tc_minmax(0,_1fr)"
        }
      >
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
          {pupil ? (
            <>
              <PupilCard
                pupil={pupil}
                canWrite={canWrite}
                onChange={() => choose(null)}
                onAddMoney={() => setAdding(true)}
              />
              {result ? <OrderOutcome result={result} onClose={() => setResult(null)} /> : null}
              {failure ? (
                <Text color="danger" role="alert">
                  {failure}
                </Text>
              ) : null}
              <BasketPanel
                priced={priced}
                busy={busy}
                canPay={canWrite}
                onPay={() => void pay()}
                onClear={() => {
                  setBasket({});
                  setResult(null);
                }}
              />
            </>
          ) : (
            <>
              <Text color="secondary">{`Find the ${lower(terms.person.one)} at the counter to begin.`}</Text>
              <PupilSearch onPick={choose} />
            </>
          )}
        </div>

        <div>
          {items.length === 0 ? (
            <Text color="tertiary">Nothing is on the menu today. Add dishes under Menu.</Text>
          ) : (
            <MenuList
              items={items}
              basket={basket}
              pupil={pupil}
              canWrite={canWrite}
              onQty={(itemId, qty) => {
                setResult(null);
                setBasket((now) => withQty(now, itemId, qty));
              }}
            />
          )}
        </div>
      </div>

      {pupil ? (
        <TopupDialog
          open={adding}
          pupil={pupil}
          onClose={() => setAdding(false)}
          onDone={(done) => {
            setAdding(false);
            setPupil({ ...pupil, balance: done.balance });
            void fetchToday().then(setFigures);
          }}
        />
      ) : null}
    </div>
  );
}
