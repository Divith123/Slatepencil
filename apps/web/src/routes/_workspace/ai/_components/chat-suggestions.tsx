import {
  Button,
  Heading,
  IconAnnouncement,
  IconCalendar,
  IconSparkles,
  type IconComponent,
} from "@repo/ui";
import { usePhrase } from "@/lib/institution/terms-context";

interface Suggestion {
  id: string;
  label: string;
  icon: IconComponent;
  prompt: string;
  /** `send` sends the prompt at once; `prefill` puts it in the box to finish. */
  mode: "send" | "prefill";
}

/** The prompts, as templates said in the institution's words. */
const SUGGESTIONS: readonly Suggestion[] = [
  {
    id: "academic-year",
    label: "Set up {an academicYear}",
    icon: IconCalendar,
    prompt: "How do I set up {an academicYear} with {term.many} and working days?",
    mode: "prefill",
  },
  {
    id: "announcement",
    label: "Draft {a notice}",
    icon: IconAnnouncement,
    prompt: "Draft a short {notice} to {parent.many} about: ",
    mode: "prefill",
  },
  {
    id: "capabilities",
    label: "See what I can do",
    icon: IconSparkles,
    prompt: "What can you do?",
    mode: "send",
  },
];

/** The question and the prompts under it on an empty chat, centred above the box. */
export function ChatSuggestions({
  onPick,
}: {
  onPick: (prompt: string, mode: Suggestion["mode"]) => void;
}) {
  const say = usePhrase();
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_4 slatepencil-p_4"
      }
    >
      <Heading level={2} size="xl" className={"slatepencil-ta_center"}>
        What can I help you with?
      </Heading>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-jc_center slatepencil-gap_2"
        }
      >
        {SUGGESTIONS.map((suggestion) => {
          const Icon = suggestion.icon;
          return (
            <Button
              key={suggestion.id}
              variant="outline"
              startIcon={<Icon />}
              onClick={() => onPick(say(suggestion.prompt), suggestion.mode)}
            >
              {say(suggestion.label)}
            </Button>
          );
        })}
      </div>
    </div>
  );
}
