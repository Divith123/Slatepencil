import { useCallback, useMemo, useState } from "react";

import { IconCalendar, IconCash, IconSchool, IconUsers, Tag } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { namedColumn } from "@/routes/_components/data-grid/columns/student-columns";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney } from "@/lib/domain/money";
import type { FeeItem } from "../../_lib/types";

export function StructureTable({
  items,
  currency,
  openId,
  onOpen,
  onAdd,
}: {
  items: FeeItem[];
  currency: string;
  openId: string | null;
  onOpen: (id: string) => void;
  onAdd?: () => void;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const everyone = `Every ${lower(terms.person.one)}`;
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(new Set());

  const columns = useMemo<GridColumn<FeeItem>[]>(
    () => [
      namedColumn<FeeItem>(280),
      {
        id: "appliesTo",
        label: "Applies to",
        icon: <IconSchool />,
        width: 170,
        tone: "secondary",
        render: (item) => item.className ?? everyone,
      },
      {
        id: "amount",
        label: "Amount",
        icon: <IconCash />,
        width: 140,
        render: (item) => formatMoney(item.amount, currency),
      },
      {
        id: "dueDate",
        label: "Due date",
        icon: <IconCalendar />,
        width: 130,
        tone: "secondary",
        render: (item) => formatDate(item.dueDate),
      },
      {
        id: "charged",
        label: "Charged",
        icon: <IconUsers />,
        width: 120,
        tone: "secondary",
        render: (item) => item.charged,
      },
    ],
    [currency, everyone, formatDate],
  );

  // The structure is listed by who it applies to, and each group can be folded away.
  const groupOf = useCallback(
    (item: FeeItem) => {
      const label = item.className ?? everyone;
      return {
        key: label,
        label: (
          <Tag color="gray" weight="medium">
            {label}
          </Tag>
        ),
      };
    },
    [everyone],
  );

  return (
    <DataGrid
      label="Fee structure"
      storageKey="fees-structure"
      columns={columns}
      rows={items}
      rowName={(item) => item.name}
      openId={openId}
      onOpen={onOpen}
      total={items.length}
      noun="fees"
      groupOf={groupOf}
      collapsed={collapsed}
      onCollapsedChange={(key, folded) =>
        setCollapsed((current) => {
          const next = new Set(current);
          if (folded) next.add(key);
          else next.delete(key);
          return next;
        })
      }
      onAdd={onAdd}
    />
  );
}
