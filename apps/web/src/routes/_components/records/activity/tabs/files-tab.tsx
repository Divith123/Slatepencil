import { useState } from "react";

import {
  Card,
  FileDropzone,
  IconDownload,
  IconFile,
  IconFileUpload,
  IconTrash,
  Link,
  Loader,
  OverflowingTextWithTooltip,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { RowActionsMenu } from "@/routes/_components/lists/controls/row-actions-menu";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { formatBytes, relativeTime } from "@/lib/time/dates";
import {
  FILE_ACCEPT,
  FILE_MAX_BYTES,
  deleteFile,
  fetchFiles,
  fileUrl,
  uploadFile,
  type RecordFile,
  type RecordRef,
} from "../data/activity-api";
import { useCollection } from "../data/use-collection";

/** The kind of file as a person says it: "PDF", "Word", "Image". */
function kindOf(file: RecordFile): string {
  const type = file.contentType;
  if (type === "application/pdf") return "PDF";
  if (type.startsWith("image/")) return "Image";
  if (type.includes("word")) return "Word";
  if (type.includes("sheet") || type === "application/vnd.ms-excel" || type.startsWith("text/csv"))
    return "Spreadsheet";
  if (type.includes("presentation") || type.includes("powerpoint")) return "Slides";
  return "Text";
}

/** Documents and pictures kept with a record: birth certificates, transfer certificates, medical notes. */
export function FilesTab({
  record,
  canEdit,
  onChanged,
}: {
  record: RecordRef;
  canEdit: boolean;
  onChanged: () => void;
}) {
  const files = useCollection<RecordFile>(() => fetchFiles(record));
  const [uploading, setUploading] = useState<string | null>(null);
  const removal = useRemoval<RecordFile>({
    remove: (file) => deleteFile(record, file.id),
    onRemoved: (file) => {
      files.drop(file.id);
      onChanged();
    },
  });

  async function send(file: File, signal?: AbortSignal) {
    setUploading(file.name);
    try {
      const uploaded = await uploadFile(record, file, signal);
      if (signal?.aborted) return;
      files.add(uploaded);
      onChanged();
    } finally {
      setUploading(null);
    }
  }

  if (files.status !== "ready") return <PanelPlaceholder error={files.error} />;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"
      }
    >
      {canEdit ? (
        <FileDropzone
          aria-label="Add a file to this record"
          accept={FILE_ACCEPT}
          maxFileSize={FILE_MAX_BYTES}
          disabled={uploading !== null}
          onFile={send}
        >
          {uploading ? <Loader /> : <IconFileUpload />}
          <Text color="secondary">
            {uploading ? `Uploading ${uploading}…` : "Drop a file here or choose one"}
          </Text>
          <Text color="tertiary">PDF, pictures, Word, Excel, PowerPoint, text. Up to 10 MB.</Text>
        </FileDropzone>
      ) : null}
      {files.items.length === 0 && !canEdit ? (
        <EmptyList
          mascot="cube"
          title="No files yet"
          description="Documents kept with this record are listed here."
        />
      ) : null}
      {files.items.length > 0 ? (
        <Card.Root width="full">
          {files.items.map((file, index) => (
            <Card.Content
              key={file.id}
              className="group"
              divider={index < files.items.length - 1 ? "line" : "none"}
            >
              <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
                <IconFile size="var(--t-icon-size-lg)" color="var(--t-font-color-tertiary)" />
                <div
                  className={
                    "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_0.5"
                  }
                >
                  <Link
                    className={"slatepencil-min-w_0px"}
                    href={fileUrl(record, file.id)}
                    download={file.name}
                    aria-label={`Download ${file.name}`}
                  >
                    <OverflowingTextWithTooltip text={file.name} />
                  </Link>
                  <Text color="tertiary">
                    {`${kindOf(file)} · ${formatBytes(file.size)} · ${file.createdByName} · ${relativeTime(file.createdAt)}`}
                  </Text>
                </div>
                <RowActionsMenu
                  label={`Options for ${file.name}`}
                  actions={[
                    {
                      id: "download",
                      label: "Download",
                      icon: <IconDownload size="var(--t-icon-size-md)" />,
                      onSelect: () => window.location.assign(fileUrl(record, file.id)),
                    },
                    ...(canEdit && file.canManage
                      ? [
                          {
                            id: "delete",
                            label: "Delete",
                            danger: true,
                            icon: <IconTrash size="var(--t-icon-size-md)" />,
                            onSelect: () => removal.ask(file),
                          },
                        ]
                      : []),
                  ]}
                />
              </div>
            </Card.Content>
          ))}
        </Card.Root>
      ) : null}
      <ConfirmDialog
        {...removal.dialog(
          "Delete this file?",
          (file) => `“${file.name}” will be deleted for good.`,
          "Delete",
        )}
      />
    </div>
  );
}
