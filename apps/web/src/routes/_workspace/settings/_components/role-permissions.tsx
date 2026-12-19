import { canDo } from "@/lib/auth/permissions";

import { Checkbox, Section, StateIconTile, Table, VisuallyHidden } from "@repo/ui";

import { RECORD_ACTIONS, SETTINGS_FLAGS, modulesFor } from "../members/_lib/permissions";
import { useTerms } from "@/lib/institution/terms-context";
import type { Role } from "@/lib/directory/members";

const MODULE_COLUMNS = "1fr 72px 72px 72px";
const SETTINGS_COLUMNS = "3fr 5fr 24px";

/** What a role may do, read-only: each module's records, then the workspace-wide settings. */
export function RolePermissions({ role }: { role: Role }) {
  const terms = useTerms();
  const allSettings = SETTINGS_FLAGS.every((flag) =>
    canDo(role.permissions, `settings.${flag.id}`),
  );
  const someSettings = SETTINGS_FLAGS.some((flag) =>
    canDo(role.permissions, `settings.${flag.id}`),
  );

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_8"}>
      <Section.Root>
        <Section.Header title="Modules" description="What this role can do in each module" />
        <div
          className={
            "slatepencil-border-bottom-style_solid slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light"
          }
        >
          <Table.Root>
            <Table.Row columns={MODULE_COLUMNS}>
              <Table.Header>Module</Table.Header>
              {RECORD_ACTIONS.map((action) => (
                <Table.Header key={action.id} align="center">
                  {action.label}
                </Table.Header>
              ))}
            </Table.Row>
            <Table.Body>
              {modulesFor(terms).map((module) => (
                <Table.Row key={module.id} columns={MODULE_COLUMNS}>
                  <Table.Cell tone="primary" className={"slatepencil-gap_1"}>
                    <module.icon size="var(--t-icon-size-md)" aria-hidden />
                    {module.label}
                  </Table.Cell>
                  {RECORD_ACTIONS.map((action) => {
                    const granted = canDo(role.permissions, `${module.id}.${action.id}`);
                    const Icon = granted ? action.granted : action.revoked;
                    return (
                      <Table.Cell key={action.id} align="center">
                        <StateIconTile tone={granted ? "accent" : "warning"} icon={<Icon />} />
                        <VisuallyHidden>
                          {`${granted ? "Can" : "Cannot"} ${action.label.toLowerCase()} ${module.label.toLowerCase()}`}
                        </VisuallyHidden>
                      </Table.Cell>
                    );
                  })}
                </Table.Row>
              ))}
            </Table.Body>
          </Table.Root>
        </div>
      </Section.Root>

      <Section.Root>
        <Section.Header title="Settings" description="Workspace-wide abilities" />
        <div
          className={
            "slatepencil-border-bottom-style_solid slatepencil-bd-b-w_default slatepencil-bd-c_border.color.light"
          }
        >
          <Table.Root>
            <Table.Row columns={SETTINGS_COLUMNS}>
              <Table.Header>Name</Table.Header>
              <Table.Header>Description</Table.Header>
              <Table.Header align="right" className={"slatepencil-pe_1"}>
                <Checkbox
                  checked={allSettings}
                  indeterminate={someSettings && !allSettings}
                  disabled
                  aria-label="All settings"
                />
              </Table.Header>
            </Table.Row>
            <Table.Body>
              {SETTINGS_FLAGS.map((flag) => (
                <Table.Row key={flag.id} columns={SETTINGS_COLUMNS}>
                  <Table.Cell tone="primary" className={"slatepencil-gap_2"}>
                    <flag.icon size="var(--t-icon-size-md)" aria-hidden />
                    {flag.label}
                  </Table.Cell>
                  <Table.Cell>{flag.description}</Table.Cell>
                  <Table.Cell align="right" className={"slatepencil-pe_1"}>
                    <Checkbox
                      checked={canDo(role.permissions, `settings.${flag.id}`)}
                      disabled
                      aria-label={flag.label}
                    />
                  </Table.Cell>
                </Table.Row>
              ))}
            </Table.Body>
          </Table.Root>
        </div>
      </Section.Root>
    </div>
  );
}
