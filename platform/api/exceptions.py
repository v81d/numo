from rest_framework.exceptions import Throttled
from rest_framework.views import exception_handler


def custom_exception_handler(exc, context):
    response = exception_handler(exc, context)

    if isinstance(exc, Throttled) and response is not None:
        wait = getattr(exc, "wait", None)

        if wait is not None:
            minutes, seconds = divmod(int(wait), 60)

            if minutes:
                remaining = f"{minutes} minute(s) {seconds} second(s)"
            else:
                remaining = f"{seconds} second(s)"

            response.data["detail"] = (
                f"You're sending requests too quickly. Please try again in {remaining}."
            )

    return response
