import { useMemo } from "react";
import type { CertificateDto } from "@/lib/domain/certificates";
import {
  IconAlignLeft,
  IconCalendar,
  IconCertificate,
  IconSchool,
  IconTag,
  IconUser,
  Tag,
  Text,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { STATUS_COLORS, kindLabel, statusLabel } from "../_lib/presentation";

/** The register as a table: its number, what it is, for whom, and how it stands. */
export function CertificatesTable({
  certificates,
  total,
  openId,
  hasMore,
  pending,
  onOpen,
  onEndReached,
}: {
  certificates: CertificateDto[];
  total: number;
  openId: string | null;
  hasMore: boolean;
  pending?: boolean;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<CertificateDto>[]>(
    () => [
      {
        id: "number",
        label: "No.",
        icon: <IconCertificate />,
        width: 150,
        tone: "secondary",
        render: (one) =>
          one.number ? (
            <Text color="secondary">{one.number}</Text>
          ) : (
            <Text color="tertiary">Not issued</Text>
          ),
      },
      {
        id: "title",
        label: "Certificate",
        icon: <IconAlignLeft />,
        width: 260,
        primary: true,
        render: (one) => (
          <Text weight="medium" overflow="ellipsis">
            {one.title}
          </Text>
        ),
      },
      {
        id: "holder",
        label: terms.person.one,
        icon: <IconSchool />,
        width: 200,
        tone: "secondary",
        render: (one) => (
          <Text color="secondary">
            {one.student.className
              ? `${one.student.name}, ${one.student.className}`
              : one.student.name}
          </Text>
        ),
      },
      {
        id: "kind",
        label: "Kind",
        icon: <IconTag />,
        width: 180,
        tone: "secondary",
        render: (one) => <Text color="secondary">{kindLabel(one.kind)}</Text>,
      },
      {
        id: "status",
        label: "Status",
        icon: <IconTag />,
        width: 110,
        render: (one) => (
          <Tag color={STATUS_COLORS[one.status]} weight="medium" overflow="keep">
            {statusLabel(one.status)}
          </Tag>
        ),
      },
      {
        id: "issued",
        label: "Issued",
        icon: <IconCalendar />,
        width: 120,
        tone: "secondary",
        render: (one) =>
          one.issuedOn ? formatDate(one.issuedOn) : <Text color="tertiary">—</Text>,
      },
      {
        id: "by",
        label: "Signed by",
        icon: <IconUser />,
        width: 160,
        tone: "secondary",
        render: (one) =>
          one.issuedByName ? (
            <Text color="secondary">{one.issuedByName}</Text>
          ) : (
            <Text color="tertiary">{`Prepared by ${one.preparedByName}`}</Text>
          ),
      },
    ],
    [terms, formatDate],
  );

  return (
    <DataGrid
      label="Certificates"
      storageKey="certificates"
      columns={columns}
      rows={certificates}
      rowName={(one) => `${one.number ?? "Draft"}, ${one.title}, ${one.student.name}`}
      openId={openId}
      onOpen={onOpen}
      total={total}
      noun={total === 1 ? "certificate" : "certificates"}
      hasMore={hasMore}
      onEndReached={onEndReached}
      pending={pending}
    />
  );
}
