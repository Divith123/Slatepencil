import { useCallback, useMemo, useState } from "react";

import { useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import {
  FilterChip,
  RecordSearch,
  ClassFilterButton,
} from "@/routes/_components/lists/controls/view-filters";
import { counted, lower } from "@/lib/institution/terms";
import { useRecordPanel, useRecords } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchFeeItems, removeFeeItem } from "../../_lib/fees-api";
import type { FeeItem } from "../../_lib/types";
import { FeeItemPanel } from "./fee-item-panel";
import { NewFeePanel } from "./new-fee-panel";
import { StructureTable } from "./structure-table";
import { useBusy } from "@/lib/ui/busy";
import type { SchoolClass } from "@/lib/directory/classes";

type Panel = { kind: "record"; id: string } | { kind: "new" } | { kind: "import" };

export function StructureView({
  initial,
  classes,
  currency,
  canEdit,
  canDelete,
}: {
  initial: FeeItem[];
  classes: SchoolClass[];
  currency: string;
  canEdit: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const { enqueueToast } = useToast();
  const fail = useFailureToast();
  const records = useRecords(initial);
  const { items, setItems } = records;
  const [search, setSearch] = useState("");
  const [classId, setClassId] = useState("");
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>();
  const [confirming, setConfirming] = useState<FeeItem | null>(null);
  const [busy, runBusy] = useBusy();

  const reload = useCallback(async () => {
    try {
      setItems(await fetchFeeItems());
    } catch {
      // The list on screen is still the last good one.
    }
  }, [setItems]);

  const visible = useMemo(() => {
    const text = search.trim().toLowerCase();
    return items.filter(
      (item) =>
        (classId === "" ||
          (classId === "none" ? item.classId === null : item.classId === classId)) &&
        (text === "" ||
          item.name.toLowerCase().includes(text) ||
          (item.className ?? "").toLowerCase().includes(text)),
    );
  }, [items, search, classId]);

  const open = shown?.kind === "record" ? items.find((item) => item.id === shown.id) : undefined;
  const filtered = search.trim() !== "" || classId !== "";
  const empty = items.length === 0;
  const classLabel =
    classId === "none"
      ? `Every ${lower(terms.person.one)}`
      : (classes.find((item) => item.id === classId)?.name ?? "");

  async function confirmRemove(item: FeeItem) {
    await runBusy(async () => {
      try {
        await removeFeeItem(item.id);
        records.drop(item.id);
        if (panel?.kind === "record" && panel.id === item.id) setPanel(null);
        setConfirming(null);
        enqueueToast({ variant: "success", children: "Fee removed", duration: 2000 });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="New fee" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="chef"
            title="No fees set up yet"
            description={
              canEdit
                ? `Add what each ${lower(terms.group.one)} pays and when it is due, then charge ${lower(terms.person.many)}.`
                : "The fee structure appears here once it has been set up."
            }
            actions={[
              canEdit && {
                label: "Import from a spreadsheet",
                onClick: () => setPanel({ kind: "import" }),
              },
              canEdit && { label: "Add a fee", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Fee structure view",
        start: <ViewName name="All fees" count={items.length.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch label="Search fees" value={search} onChange={setSearch} />
            <ClassFilterButton
              classes={classes}
              allLabel="All fees"
              noneLabel={`Every ${lower(terms.person.one)}`}
              value={classId}
              onChange={setClassId}
            />
            <BulkImportMenu
              kind="fees"
              onImport={canEdit ? () => setPanel({ kind: "import" }) : undefined}
            />
          </>
        ),
        details:
          classId !== "" ? (
            <FilterChip name={terms.group.one} label={classLabel} onClear={() => setClassId("")} />
          ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "import" ? "Import fees" : shown?.kind === "new" ? "New fee" : "Fee",
        content:
          shown?.kind === "import" ? (
            <BulkImportPanel kind="fees" onImported={() => void reload()} onClose={closePanel} />
          ) : shown?.kind === "new" ? (
            <NewFeePanel
              classes={classes}
              currency={currency}
              onClose={closePanel}
              onCreated={(created) => {
                void reload();
                if (created.length === 1 && created[0]) {
                  setPanel({ kind: "record", id: created[0].id });
                } else {
                  setPanel(null);
                  enqueueToast({
                    variant: "success",
                    children: `Added to ${counted(created.length, terms.group)}`,
                    duration: 2000,
                  });
                }
              }}
            />
          ) : open ? (
            <FeeItemPanel
              key={open.id}
              item={open}
              currency={currency}
              classes={classes}
              canEdit={canEdit}
              canDelete={canDelete}
              onChanged={records.replace}
              onCharged={() => void reload()}
              onDelete={() => setConfirming(open)}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={{
        open: confirming !== null,
        title: "Remove fee",
        body: confirming
          ? `${confirming.name} will be removed from the fee structure. Charges already raised from it stay on each ${lower(terms.person.one)}'s account.`
          : "",
        confirmLabel: "Remove",
        tone: "danger",
        busy,
        onCancel: () => setConfirming(null),
        onConfirm: () => confirming && void confirmRemove(confirming),
      }}
    >
      {visible.length === 0 ? (
        <ListMessage>{filtered ? "No fees match this search." : ""}</ListMessage>
      ) : (
        <StructureTable
          items={visible}
          currency={currency}
          openId={panel?.kind === "record" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "record", id })}
          onAdd={canEdit && !filtered ? () => setPanel({ kind: "new" }) : undefined}
        />
      )}
    </RecordListLayout>
  );
}
