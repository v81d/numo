import tempfile
from pathlib import Path
from uuid import uuid4

import typst
from django.core.files.base import ContentFile

from .models import Problem

# NOTE: path to the problem template
PROBLEM_TEMPLATE_PATH = Path(__file__).parent / "templates" / "problem.typ"


def render_typst(content: str, heading: str | None = None) -> bytes:
    with tempfile.TemporaryDirectory() as temp_dir:
        output_path = Path(temp_dir) / "render.png"

        typst.compile(
            input=str(PROBLEM_TEMPLATE_PATH),
            output=str(output_path),
            format="png",
            ppi=144,
            sys_inputs={
                **({"heading": heading} if heading is not None else {}),
                "content": content,
            },
        )

        return output_path.read_bytes()


def render_problem_images(problem: Problem):
    statement_image = render_typst(
        content=problem.statement,
    )
    solution_image = render_typst(
        heading="Solution",
        content=problem.solution,
    )

    # save old ones so we can delete them later
    old_statement = problem.rendered_statement.name
    old_solution = problem.rendered_solution.name

    # replace with new images
    problem.rendered_statement.save(
        f"problem-{problem.pk}-{uuid4().hex}.png",
        ContentFile(statement_image),
        save=False,
    )
    problem.rendered_solution.save(
        f"solution-{problem.pk}-{uuid4().hex}.png",
        ContentFile(solution_image),
        save=False,
    )

    # update fields
    Problem.objects.filter(pk=problem.pk).update(
        rendered_statement=problem.rendered_statement.name,
        rendered_solution=problem.rendered_solution.name,
    )

    # delete old images
    if old_statement:
        problem.rendered_statement.storage.delete(old_statement)
    if old_solution:
        problem.rendered_solution.storage.delete(old_solution)
