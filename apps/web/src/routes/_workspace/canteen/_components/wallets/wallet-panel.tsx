import { useCallback, useEffect, useState } from "react";

import {
  Button,
  Chip,
  DetailSection,
  Heading,
  IconCash,
  IconTag,
  IconUser,
  IconWallet,
  PropertyList,
  SidePanel,
  Tag,
  Text,
} from "@repo/ui";

import { LEDGER_KIND_LABELS, type LedgerEntryDto, type TopupResultDto } from "@/lib/domain/canteen";

import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";
import { useMoney } from "@/lib/format/currency-context";
import { stampOf } from "@/lib/time/stamps";
import { useBusy } from "@/lib/ui/busy";
import { adjustWallet, fetchLedger, setLimit } from "../../_lib/canteen-api";
import type { WalletRow } from "../../_lib/rows";
import { AdjustDialog, LimitDialog } from "./wallet-dialogs";
import { TopupDialog } from "./topup-dialog";

const SHOWN = 20;

/**
 * One wallet beside the list: what it holds, the limit on a day's spending, and the last
 * movements of money in and out, each with the balance it left. Adding money is for the counter;
 * correcting a balance and setting a limit are for people trusted with money.
 */
export function WalletPanel({
  wallet,
  canAddMoney,
  canManage,
  onChanged,
  onClose,
}: {
  wallet: WalletRow;
  canAddMoney: boolean;
  canManage: boolean;
  onChanged: () => void;
  onClose: () => void;
}) {
  const money = useMoney();
  const [entries, setEntries] = useState<LedgerEntryDto[] | null>(null);
  const [total, setTotal] = useState(0);
  const [dialog, setDialog] = useState<"topup" | "adjust" | "limit" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  const load = useCallback(() => {
    fetchLedger({ studentId: wallet.studentId }, 0, SHOWN)
      .then((page) => {
        setEntries(page.entries);
        setTotal(page.total);
      })
      .catch(() => setEntries([]));
  }, [wallet.studentId]);

  useEffect(() => load(), [load]);

  function done() {
    setDialog(null);
    setError(null);
    load();
    onChanged();
  }

  async function guarded(action: () => Promise<unknown>, fallback: string) {
    await runBusy(async () => {
      setError(null);
      try {
        await action();
        done();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : fallback);
      }
    });
  }

  return (
    <>
      <RecordPanelTopBar
        chip={
          <Chip variant="soft" startElement={<IconWallet size="var(--t-icon-size-md)" />}>
            {wallet.name}
          </Chip>
        }
        onClose={onClose}
      />
      <SidePanel.Body>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          <Heading level={2} size="lg">
            {money(wallet.balance)}
          </Heading>
          <Text color="tertiary">
            {[wallet.name, wallet.admissionNumber, wallet.className].filter(Boolean).join(" · ")}
          </Text>
        </div>
        <PropertyList.Root>
          <PropertyList.Property icon={<IconUser />} label="Spent today">
            {wallet.spentToday > 0 ? money(wallet.spentToday) : "Nothing"}
          </PropertyList.Property>
          <PropertyList.Property icon={<IconCash />} label="Daily limit">
            {wallet.dailyLimit === null ? "None" : money(wallet.dailyLimit)}
          </PropertyList.Property>
        </PropertyList.Root>

        {canAddMoney || canManage ? (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2 slatepencil-px_3 slatepencil-py_3"
            }
          >
            {canAddMoney ? (
              <Button size="sm" variant="solid" color="accent" onClick={() => setDialog("topup")}>
                Add money
              </Button>
            ) : null}
            {canManage ? (
              <>
                <Button size="sm" onClick={() => setDialog("limit")}>
                  Daily limit
                </Button>
                <Button size="sm" onClick={() => setDialog("adjust")}>
                  Correct the balance
                </Button>
              </>
            ) : null}
          </div>
        ) : null}

        <DetailSection title="Movements" count={total}>
          {entries === null ? (
            <div className={"slatepencil-px_3"}>
              <Text color="tertiary">Loading…</Text>
            </div>
          ) : entries.length === 0 ? (
            <div className={"slatepencil-px_3"}>
              <Text color="tertiary">No money has moved yet.</Text>
            </div>
          ) : (
            entries.map((entry) => (
              <div
                key={entry.id}
                className={
                  "slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1"
                }
              >
                <div className={"slatepencil-min-w_0px"}>
                  <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
                    <Tag color={entry.delta > 0 ? "green" : "gray"} startIcon={<IconTag />}>
                      {LEDGER_KIND_LABELS[entry.kind]}
                    </Tag>
                    {entry.orderNumber !== null ? (
                      <Text color="tertiary">{`Order ${entry.orderNumber}`}</Text>
                    ) : null}
                  </div>
                  <Text color="tertiary">
                    {[stampOf(entry.at), entry.note, entry.actorName].filter(Boolean).join(" · ")}
                  </Text>
                </div>
                <div className={"slatepencil-ta_end slatepencil-flex-sh_0"}>
                  <Text weight="medium" color={entry.delta > 0 ? "primary" : "secondary"}>
                    {`${entry.delta > 0 ? "+" : ""}${money(entry.delta)}`}
                  </Text>
                  <Text color="tertiary">{`Left ${money(entry.balanceAfter)}`}</Text>
                </div>
              </div>
            ))
          )}
        </DetailSection>
      </SidePanel.Body>

      <TopupDialog
        open={dialog === "topup"}
        pupil={{ studentId: wallet.studentId, name: wallet.name }}
        onClose={() => setDialog(null)}
        onDone={(_result: TopupResultDto) => done()}
      />
      <AdjustDialog
        open={dialog === "adjust"}
        busy={busy}
        name={wallet.name}
        error={error}
        onSubmit={(delta, reason) =>
          void guarded(
            () => adjustWallet({ studentId: wallet.studentId, delta, reason }),
            "The balance could not be corrected.",
          )
        }
        onClose={() => {
          setDialog(null);
          setError(null);
        }}
      />
      <LimitDialog
        open={dialog === "limit"}
        busy={busy}
        name={wallet.name}
        current={wallet.dailyLimit}
        error={error}
        onSubmit={(limit) =>
          void guarded(() => setLimit(wallet.studentId, limit), "The limit could not be saved.")
        }
        onClose={() => {
          setDialog(null);
          setError(null);
        }}
      />
    </>
  );
}
