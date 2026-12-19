import { QUESTION_TYPES, type FormQuestion } from "@/lib/domain/forms";
import { Card, Tag, Text } from "@repo/ui";

/** The questions of a form as a reader sees them, for someone who may look but not change. */
export function QuestionsReader({ questions }: { questions: readonly FormQuestion[] }) {
  if (questions.length === 0) {
    return (
      <div className={"slatepencil-p_6"}>
        <Text color="secondary">No questions have been written yet.</Text>
      </div>
    );
  }
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"
      }
    >
      {questions.map((question, index) => (
        <Card.Root key={question.id} width="full">
          <Card.Content>
            <section
              aria-label={`Question ${index + 1}`}
              className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}
            >
              <Text weight="medium">{`${index + 1}. ${question.label}`}</Text>
              <Text color="tertiary">{`Asked because: ${question.why}`}</Text>
              <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_1.5"}>
                <Tag color="gray" weight="medium">
                  {QUESTION_TYPES.find((one) => one.id === question.type)?.label}
                </Tag>
                {question.required ? (
                  <Tag color="gray" weight="medium">
                    Needed
                  </Tag>
                ) : null}
                {question.sensitive ? (
                  <Tag color="amber" weight="medium">
                    Sensitive
                  </Tag>
                ) : null}
              </div>
              {question.options.length > 0 ? (
                <Text color="secondary">{question.options.join(", ")}</Text>
              ) : null}
            </section>
          </Card.Content>
        </Card.Root>
      ))}
    </div>
  );
}
