import { IconFilter, IconSort, IconUsers, ViewBarPicker } from "@repo/ui";

import {
  AUDIENCES,
  STATUS_LABELS,
  type NoticeAudience,
  type NoticeSort,
  type NoticeStatus,
} from "../_lib/types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useAudienceLabels } from "../_lib/use-audience";

const SORTS: { id: NoticeSort; label: string }[] = [
  { id: "newest", label: "Pinned, then newest" },
  { id: "oldest", label: "Oldest first" },
];

export function StatusButton({
  value,
  onChange,
}: {
  value: NoticeStatus | "";
  onChange: (next: NoticeStatus | "") => void;
}) {
  const terms = useTerms();
  return (
    <ViewBarPicker
      label="Status"
      title="Status"
      icon={<IconFilter size="var(--t-icon-size-md)" />}
      options={[
        { id: "", label: `All ${lower(terms.notice.many)}` },
        { id: "published", label: STATUS_LABELS.published },
        { id: "draft", label: "Drafts" },
        { id: "expired", label: STATUS_LABELS.expired },
      ]}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(next as NoticeStatus | "")}
    />
  );
}

export function AudienceButton({
  value,
  onChange,
}: {
  value: NoticeAudience | "";
  onChange: (next: NoticeAudience | "") => void;
}) {
  const audienceLabels = useAudienceLabels();
  return (
    <ViewBarPicker
      label="Audience"
      title="Audience"
      icon={<IconUsers size="var(--t-icon-size-md)" />}
      options={[
        { id: "", label: "Anyone" },
        ...AUDIENCES.map((id) => ({ id, label: audienceLabels[id] })),
      ]}
      value={value}
      active={value !== ""}
      onValueChange={(next) => onChange(next as NoticeAudience | "")}
    />
  );
}

export function SortButton({
  value,
  onChange,
}: {
  value: NoticeSort;
  onChange: (next: NoticeSort) => void;
}) {
  return (
    <ViewBarPicker
      label="Sort"
      title="Sort"
      icon={<IconSort size="var(--t-icon-size-md)" />}
      options={SORTS}
      value={value}
      active={value !== "newest"}
      onValueChange={(next) => onChange(next as NoticeSort)}
    />
  );
}
