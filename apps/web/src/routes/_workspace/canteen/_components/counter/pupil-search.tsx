import { useEffect, useRef, useState } from "react";

import { ListItem, SearchInput, Text } from "@repo/ui";

import { CANTEEN_LIMITS, type PupilDto } from "@/lib/domain/canteen";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useMoney } from "@/lib/format/currency-context";
import { findPupils } from "../../_lib/canteen-api";
import { DietTags } from "../diets/diet-tags";

/**
 * Finding who is at the counter: a few letters of a name or number, and the matches under it with
 * what each holds and what each must not eat, so the right one is picked and the warning is seen
 * before anything is sold. It answers a handful at a time and never lists the whole register.
 */
export function PupilSearch({ onPick }: { onPick: (pupil: PupilDto) => void }) {
  const terms = useTerms();
  const money = useMoney();
  const [text, setText] = useState("");
  const [found, setFound] = useState<PupilDto[]>([]);
  const [failed, setFailed] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const ready = text.trim().length >= CANTEEN_LIMITS.lookupMin;

  // The till starts at the search, so a name can be typed the moment it is shown.
  useEffect(() => {
    box.current?.querySelector("input")?.focus();
  }, []);

  useEffect(() => {
    if (!ready) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      findPupils(text, controller.signal)
        .then((pupils) => {
          setFound(pupils);
          setFailed(false);
        })
        .catch((failure: unknown) => {
          if (!controller.signal.aborted) setFailed(true);
          void failure;
        });
    }, 200);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [text, ready]);

  const shown = ready ? found : [];

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
      <div ref={box}>
        <SearchInput
          aria-label={`Find ${lower(terms.person.one)}`}
          placeholder={`Name or ${lower(terms.idNumber)}`}
          value={text}
          onValueChange={setText}
          maxLength={80}
        />
      </div>
      {!ready ? (
        <Text color="tertiary">{`Type at least ${CANTEEN_LIMITS.lookupMin} letters of a name or ${lower(terms.idNumber)}.`}</Text>
      ) : failed ? (
        <Text color="danger" role="alert">
          The search did not go through. Try again.
        </Text>
      ) : shown.length === 0 ? (
        <Text color="tertiary">{`No ${lower(terms.person.one)} matches that.`}</Text>
      ) : (
        <ul className={"slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0"}>
          {shown.map((pupil) => (
            <li key={pupil.studentId}>
              <ListItem
                onClick={() => onPick(pupil)}
                description={
                  <span
                    className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1"}
                  >
                    <Text color="tertiary">
                      {[pupil.admissionNumber, pupil.className, money(pupil.balance)]
                        .filter(Boolean)
                        .join(" · ")}
                    </Text>
                    <DietTags allergens={pupil.allergens} diets={pupil.diets} />
                  </span>
                }
              >
                {pupil.name}
              </ListItem>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
