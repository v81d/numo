import shutil
import tempfile
from pathlib import Path
from uuid import uuid4

import typst
from django.core.files.base import ContentFile

from .models import Problem

# NOTE: path to the problem template
PROBLEM_TEMPLATE_PATH = Path(__file__).parent / "templates" / "problem.typ"


def render_typst(
    content: str,
    heading: str | None = None,
    diagrams=(),
) -> bytes:
    with tempfile.TemporaryDirectory() as temp_dir:
        temp_path = Path(temp_dir)
        input_path = temp_path / "problem.typ"
        output_path = temp_path / "render.png"
        diagrams_path = temp_path / "diagrams"

        # copy the template into the temp dir
        shutil.copy2(PROBLEM_TEMPLATE_PATH, input_path)

        # copy diagrams and replace their placeholders
        if diagrams:
            diagrams_path.mkdir()

            for diagram in diagrams:
                suffix = Path(diagram.image.name).suffix
                filename = f"{uuid4().hex}{suffix}"
                image_path = diagrams_path / filename

                with diagram.image.open("rb") as source:
                    with image_path.open("wb") as destination:
                        shutil.copyfileobj(source, destination)

                placeholder = f"{{{{diagram:{diagram.label}}}}}"
                image_expression = (
                    f'#align(center)[#figure(image("diagrams/{filename}", width: 80%), '
                    f"caption: [{diagram.caption}])]"
                    if diagram.caption
                    else f'#align(center)[#image("diagrams/{filename}", width: 80%)]'
                )

                content = content.replace(
                    placeholder,
                    image_expression,
                )

        typst.compile(
            input=str(input_path),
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
    diagrams = list(problem.diagrams.all())

    statement_image = render_typst(
        content=problem.statement,
        diagrams=diagrams,
    )
    solution_image = render_typst(
        heading="Solution",
        content=problem.solution,
        diagrams=diagrams,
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
