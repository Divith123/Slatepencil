import type { QuestionVersionDto } from "@/lib/domain/questions";
import { IconCheck, Tag, Text } from "@repo/ui";

import { DIFFICULTY_COLORS, DIFFICULTY_LABELS, choiceLetter } from "../../_lib/format";

/** One version of a question as it reads, with the right choice marked for those who may know it. */
export function QuestionReader({ version }: { version: QuestionVersionDto }) {
  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}>
      <Text className={"slatepencil-white-space_pre-wrap"}>
        {version.stem || "Not written yet."}
      </Text>
      <ol
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-m_0 slatepencil-p_0 slatepencil-li-s_none"
        }
      >
        {version.options.map((option, index) => (
          <li
            key={option.id}
            className={
              option.correct
                ? "slatepencil-d_flex slatepencil-ai_baseline slatepencil-gap_3 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.success slatepencil-px_3 slatepencil-py_2"
                : "slatepencil-d_flex slatepencil-ai_baseline slatepencil-gap_3 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-px_3 slatepencil-py_2"
            }
          >
            <Text color="tertiary" weight="medium">
              {choiceLetter(index)}
            </Text>
            <Text className={"slatepencil-flex_1 slatepencil-white-space_pre-wrap"}>
              {option.text}
            </Text>
            {option.correct ? (
              <span className={"slatepencil-d_inline-flex slatepencil-ai_center slatepencil-gap_1"}>
                <IconCheck size={16} aria-hidden />
                <Text color="success" weight="medium">
                  Right answer
                </Text>
              </span>
            ) : null}
          </li>
        ))}
      </ol>
      {version.explanation ? (
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <Text weight="medium">Explanation</Text>
          <Text color="secondary" className={"slatepencil-white-space_pre-wrap"}>
            {version.explanation}
          </Text>
        </div>
      ) : null}
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        <Tag color={DIFFICULTY_COLORS[version.difficulty]} weight="medium">
          {DIFFICULTY_LABELS[version.difficulty]}
        </Tag>
        <Tag color="gray" weight="medium">
          {version.marks === 1 ? "1 mark" : `${version.marks} marks`}
        </Tag>
        {version.tags.map((tag) => (
          <Tag key={tag} color="gray">
            {tag}
          </Tag>
        ))}
      </div>
    </div>
  );
}
