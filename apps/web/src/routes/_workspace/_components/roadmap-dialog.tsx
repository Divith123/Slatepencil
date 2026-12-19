import { useTerms } from "@/lib/institution/terms-context";
import { Dialog, Text } from "@repo/ui";

import { areaLabel, NAV_AREAS } from "../_lib/nav/areas";
import { useNavWho } from "../_lib/nav/visibility/use-visible-sections";
import { visibleSections } from "../_lib/nav/visibility/visible-sections";

/**
 * The Roadmap (master spec 11.4, 12.2): everything this kind of institution will have and does not yet,
 * for the people who plan. Nothing here links anywhere, because none of it opens. The state is
 * written out, never only a colour. Optional modules are the ones an institution can switch on.
 * The search (`Ctrl+K`) has a Planning category that opens this list for the same people.
 * FUTURE(spec 12.2): per-subpage detail for modules that are partly built does not exist; the list
 * here is the whole of it.
 */
export function RoadmapDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const who = useNavWho();
  const terms = useTerms();

  const areas = NAV_AREAS.map((area) => ({
    id: area.id,
    label: areaLabel(area, terms.type),
    sections: visibleSections(area, who, "roadmap"),
  })).filter((area) => area.sections.length > 0);
  const total = areas.reduce(
    (sum, area) => sum + area.sections.reduce((n, section) => n + section.entries.length, 0),
    0,
  );

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Popup size="lg">
        <Dialog.Header>
          <Dialog.Title>Roadmap</Dialog.Title>
          <Dialog.Description>
            {total} modules are planned for your {terms.institution.one.toLowerCase()}. None of them
            opens yet.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div
            className={
              "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-cg_6 slatepencil-rg_5 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr)) lg:slatepencil-grid-tc_repeat(3,_minmax(0,_1fr))"
            }
          >
            {areas.map((area) => (
              <section
                key={area.id}
                aria-label={area.label}
                className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
              >
                <Text weight="semi-bold">{area.label}</Text>
                {area.sections.map((section) => (
                  <div
                    key={section.title}
                    className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}
                  >
                    <Text color="secondary" size="sm">
                      {section.title}
                    </Text>
                    <ul
                      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}
                    >
                      {section.entries.map((entry) => (
                        <li
                          key={entry.id}
                          className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
                        >
                          <entry.icon size={16} aria-hidden />
                          <Text>
                            {entry.label}
                            <Text render={<span />} color="secondary">
                              {entry.optional ? " · Optional" : " · Planned"}
                            </Text>
                          </Text>
                        </li>
                      ))}
                    </ul>
                  </div>
                ))}
              </section>
            ))}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Close</Dialog.Close>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
