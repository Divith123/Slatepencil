import { useState, type ReactNode } from "react";
import { useRouter } from "@/lib/nav";

import {
  Avatar,
  Button,
  Dropdown,
  Heading,
  IconDotsVertical,
  IconTrash,
  LightIconButton,
  Text,
  useIsMobile,
} from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { PageActions } from "@/lib/shell/page-actions";
import { usePageTitle } from "@/lib/shell/page-title";
import { ConfirmDialog } from "../../dialogs/confirm-dialog";
import { PanelPlaceholder } from "./panel-placeholder";
import { RecordTabs, type RecordSection } from "../activity/record-tabs";
import type { RecordRef } from "../activity/data/activity-api";
import { useBusy } from "@/lib/ui/busy";

/**
 * A record on a page of its own: what the institution keeps on it on the left, and on the right
 * the tabs this kind of record has — its own sections first, then what has happened to it, with
 * notes, tasks, files and meetings. On a phone the details become a tab. The page that uses it
 * supplies the details, the sections and says what deleting means.
 */
export function RecordPage({
  record,
  id,
  name,
  loaded,
  failed,
  listHref,
  listLabel,
  noun,
  canEdit,
  canDelete,
  people,
  details,
  phoneDetails,
  sections,
  actions,
  remove,
  consequences,
}: {
  record: RecordRef;
  id: string;
  /** The record's name, once it has loaded. */
  name: string | undefined;
  loaded: boolean;
  failed: string | null;
  /** Where the list is: "/students". */
  listHref: string;
  /** "Back to students". */
  listLabel: string;
  /** What the record is called, lower case: "student". */
  noun: string;
  canEdit: boolean;
  canDelete: boolean;
  people: { name: string; role: string }[];
  /** The record's fields, beside the tabs; the page heads them with the name. */
  details: ReactNode;
  /** The same fields as the first tab on a phone, where nothing else shows the name. */
  phoneDetails: ReactNode;
  /** What this kind of record has of its own, before the tabs every record shares. */
  sections?: readonly RecordSection[];
  /** What can be done to the record, shown in the header beside the options menu. */
  actions?: ReactNode;
  remove: () => Promise<void>;
  /** What goes with it, for the question before deleting: "with their guardians, notes, tasks...". */
  consequences: string;
}) {
  const router = useRouter();
  const isMobile = useIsMobile();
  const fail = useFailureToast();
  const [asking, setAsking] = useState(false);
  const [busy, runBusy] = useBusy();
  usePageTitle(name);
  const capitalised = `${noun.charAt(0).toUpperCase()}${noun.slice(1)}`;

  async function confirm() {
    await runBusy(async () => {
      try {
        await remove();
        router.push(listHref);
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (!loaded) {
    return failed ? (
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_3 slatepencil-p_6"
        }
      >
        <Text color="danger" role="alert">
          {failed}
        </Text>
        <Button onClick={() => router.push(listHref)}>{listLabel}</Button>
      </div>
    ) : (
      <PanelPlaceholder error={null} />
    );
  }

  return (
    <>
      {actions || canDelete ? (
        <PageActions>
          {actions}
          {canDelete ? (
            <Dropdown.Root type="menu">
              <Dropdown.Trigger
                render={
                  <LightIconButton
                    size="md"
                    emphasis="subtle"
                    aria-label={`${capitalised} options`}
                  >
                    <IconDotsVertical />
                  </LightIconButton>
                }
              />
              <Dropdown.Content align="end">
                <Dropdown.Section>
                  <Dropdown.ActionItem
                    color="danger"
                    startIcon={<IconTrash size="var(--t-icon-size-md)" />}
                    onClick={() => setAsking(true)}
                  >
                    {`Delete ${noun}`}
                  </Dropdown.ActionItem>
                </Dropdown.Section>
              </Dropdown.Content>
            </Dropdown.Root>
          ) : null}
        </PageActions>
      ) : null}
      <div className={"slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1"}>
        {isMobile ? null : (
          <aside
            aria-label={`${capitalised} details`}
            className={
              "slatepencil-d_flex slatepencil-w_380px slatepencil-flex-sh_0 slatepencil-flex-d_column slatepencil-ov-y_auto slatepencil-border-right-style_solid slatepencil-bd-r-w_default slatepencil-bd-c_border.color.light"
            }
          >
            <div
              className={
                "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3 slatepencil-px_3 slatepencil-pt_4"
              }
            >
              <Avatar colorSeed={id} name={name} shape="circle" size="lg" />
              <Heading level={2} size="lg">
                {name}
              </Heading>
            </div>
            {details}
          </aside>
        )}
        <section
          aria-label="Activity"
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
          }
        >
          <RecordTabs
            record={record}
            canEdit={canEdit}
            people={people}
            details={isMobile ? phoneDetails : undefined}
            sections={sections}
          />
        </section>
      </div>
      <ConfirmDialog
        open={asking}
        title={`Delete this ${noun}?`}
        body={`${name} will be deleted for good, ${consequences}`}
        confirmLabel={`Delete ${noun}`}
        tone="danger"
        busy={busy}
        onCancel={() => setAsking(false)}
        onConfirm={() => void confirm()}
      />
    </>
  );
}
