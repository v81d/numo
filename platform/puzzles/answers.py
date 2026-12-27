from decimal import Decimal, InvalidOperation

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

    return verify(
        gold,
        answer,
        timeout_seconds=None,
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
            case Problem.AnswerType.INTEGER:
                value = data.get("value")
                return parse_integer(value) == problem.integer_answer.value
            case Problem.AnswerType.DECIMAL:
                value = Decimal(str(data["value"]))

                if not value.is_finite():
                    raise ValueError

                expected_answer = problem.decimal_answer

                return abs(value - expected_answer.value) <= expected_answer.tolerance
            case Problem.AnswerType.FRACTION:
                numerator = parse_integer(data["numerator"])
                denominator = parse_integer(data["denominator"])

                if denominator == 0:
                    raise ValueError

                expected_answer = problem.fraction_answer

                # cross-multiplication
                return (
                    numerator * expected_answer.denominator
                    == expected_answer.numerator * denominator
                )
            case Problem.AnswerType.EXPRESSION:
                expression = data["value"]
                expected = problem.expression_answer.expression
                return check_expression_equivalence(expression, expected)
            case Problem.AnswerType.MULTIPLE_CHOICE:
                option_id = data["selected_option_id"]

                if not isinstance(option_id, int):
                    raise ValueError

                return option_id == problem.multiple_choice_answer.correct_option.id
    except KeyError:
        raise ParseError("Some or all of the required answer fields are missing.")
    except (ValueError, TypeError, InvalidOperation):
        raise ParseError("The answer contains a formatting mismatch.")

    raise ParseError("The answer type is not supported.")
