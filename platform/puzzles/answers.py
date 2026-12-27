from decimal import InvalidOperation

from math_verify import parse, verify
from math_verify.parser import LatexExtractionConfig
from rest_framework.exceptions import ParseError
from wrapt_timeout_decorator import timeout

from .models import Problem


@timeout(10, use_signals=False)
def compare_expressions(
    submitted_expression: str, expected_expressions: list[str]
) -> bool:
    def _compare_expression(expected_expression: str) -> bool:
        gold = parse(
            f"\\({expected_expression}\\)",
            extraction_config=[LatexExtractionConfig()],
            extraction_mode="any_match",
            fallback_mode="no_fallback",
            parsing_timeout=5,
        )
        answer = parse(
            f"\\({submitted_expression}\\)",
            extraction_config=[LatexExtractionConfig()],
            extraction_mode="any_match",
            fallback_mode="no_fallback",
            parsing_timeout=5,
        )

        if not gold or not answer:
            return False

        return verify(gold, answer, timeout_seconds=3)

    return any(
        _compare_expression(expected_expression)
        for expected_expression in expected_expressions
    )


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
                expected_expressions = list(
                    problem.accepted_expression_answers.values_list(
                        "expression", flat=True
                    )
                )
                return compare_expressions(expression, expected_expressions)
            case Problem.AnswerType.MULTIPLE_CHOICE:
                option_id = data["option_id"]

                if not isinstance(option_id, int):
                    raise ValueError

                return option_id == problem.multiple_choice_answer.correct_option.id
    except KeyError:
        raise ParseError("Some or all of the required answer fields are missing.")
    except (ValueError, TypeError, InvalidOperation):
        raise ParseError("The answer contains a formatting mismatch.")
    except TimeoutError:
        raise ParseError(
            "The expression could not be checked within a reasonable amount of time."
        )

    raise ParseError("The answer type is not supported.")
