from decimal import InvalidOperation

from math_verify import parse, verify
from math_verify.parser import LatexExtractionConfig
from rest_framework.exceptions import ParseError

from .models import Problem


def check_expression_equivalence(submitted: str, expected: str) -> bool:
    gold = parse(
        f"\\({expected}\\)",
        extraction_config=[LatexExtractionConfig()],
        extraction_mode="any_match",
        fallback_mode="no_fallback",
        parsing_timeout=None,
    )
    answer = parse(
        f"\\({submitted}\\)",
        extraction_config=[LatexExtractionConfig()],
        extraction_mode="any_match",
        fallback_mode="no_fallback",
        parsing_timeout=None,
    )

    if not gold or not answer:
        return False

    return verify(gold, answer, timeout_seconds=None)


def check_problem_answer(problem, data) -> bool:
    answer_type = data.get("type")

    if answer_type != problem.answer_type:
        return False

    def parse_integer(value):
        if isinstance(value, bool):
            raise ValueError

        parsed_value = int(value)

        # reject decimal strings
        if str(parsed_value) != str(value).strip():
            raise ValueError

        return parsed_value

    try:
        match answer_type:
            case Problem.AnswerType.EXPRESSION:
                expression = data["value"]
                return any(
                    check_expression_equivalence(expression, accepted.expression)
                    for accepted in problem.accepted_expression_answers.all()
                )
            case Problem.AnswerType.MULTIPLE_CHOICE:
                option_id = data["option_id"]

                if not isinstance(option_id, int):
                    raise ValueError

                return option_id == problem.multiple_choice_answer.correct_option.id
    except KeyError:
        raise ParseError("Some or all of the required answer fields are missing.")
    except (ValueError, TypeError, InvalidOperation):
        raise ParseError("The answer contains a formatting mismatch.")

    raise ParseError("The answer type is not supported.")
