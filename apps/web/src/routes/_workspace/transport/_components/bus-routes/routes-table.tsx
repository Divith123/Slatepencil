import { useMemo } from "react";

import {
  IconBankCard,
  IconPin,
  IconRoute,
  IconBus,
  IconSquareRoundedCheck,
  IconTag,
  IconUsers,
  Tag,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { formatMoney } from "@/lib/domain/money";
import type { Route } from "../../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";

/** The roads as a table: one row per route, with its bus, stops and how many sit on it. */
export function RoutesTable({
  routes,
  currency,
  openId,
  onOpen,
}: {
  routes: Route[];
  currency: string;
  openId: string | null;
  onOpen: (id: string) => void;
}) {
  const terms = useTerms();
  const columns = useMemo<GridColumn<Route>[]>(
    () => [
      {
        id: "code",
        label: "Code",
        icon: <IconTag />,
        width: 80,
        primary: true,
        render: (route) => <Text weight="medium">{route.code}</Text>,
      },
      {
        id: "name",
        label: "Route",
        icon: <IconRoute />,
        width: 200,
        render: (route) => <Text>{route.name}</Text>,
      },
      {
        id: "vehicle",
        label: "Bus",
        icon: <IconBus />,
        width: 160,
        tone: "secondary",
        render: (route) => <Text color="secondary">{route.vehicleName ?? "—"}</Text>,
      },
      {
        id: "stops",
        label: "Stops",
        icon: <IconPin />,
        width: 80,
        render: (route) => <Text color="secondary">{route.stops.length}</Text>,
      },
      {
        id: "students",
        label: terms.person.many,
        icon: <IconUsers />,
        width: 90,
        render: (route) => <Text>{route.studentCount}</Text>,
      },
      {
        id: "fee",
        label: "Monthly fee",
        icon: <IconBankCard />,
        width: 120,
        render: (route) => <Text>{formatMoney(route.monthlyFee, currency)}</Text>,
      },
      {
        id: "active",
        label: "Status",
        icon: <IconSquareRoundedCheck />,
        width: 100,
        render: (route) => (
          <Tag color={route.active ? "green" : "gray"} weight="medium">
            {route.active ? "Running" : "Paused"}
          </Tag>
        ),
      },
    ],
    [terms, currency],
  );

  return (
    <DataGrid
      label="Routes"
      storageKey="transport-routes"
      columns={columns}
      rows={routes}
      rowName={(route) => `${route.code} — ${route.name}`}
      openId={openId}
      onOpen={onOpen}
      total={routes.length}
      noun={routes.length === 1 ? "route" : "routes"}
    />
  );
}
