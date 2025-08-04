import pathlib
from collections.abc import Callable, Iterator
from enum import StrEnum
from io import BytesIO

from fastapi import UploadFile
from fastapi.responses import StreamingResponse
from PIL import Image

from colladraw_py.infra.logging import get_logger

logger = get_logger(__name__)


class TaskStatus(StrEnum):
    PENDING = "pending"
    RUNNING = "running"
    COMPLETED = "completed"
    FAILED = "failed"


tasks_outputs: dict[str, tuple[TaskStatus, Image.Image | str | None]] = {}


async def upload_file_to_path(file: UploadFile) -> pathlib.Path:
    """Convert an uploaded file to a PIL Image."""
    file_bytes = await file.read()
    file_path = pathlib.Path(f"/tmp/{file.filename}")
    with open(file_path, "wb") as f:
        f.write(file_bytes)
    return file_path


async def upload_file_to_image(file: UploadFile) -> Image.Image:
    """Convert an uploaded file to a PIL Image."""
    image_bytes = await file.read()
    image = Image.open(BytesIO(image_bytes)).convert("RGB")
    return image


def file_generator(file_path: pathlib.Path, chunk_size: int) -> Iterator[bytes]:
    """Yield file content in chunks.

    Note that the default chunk size of FastAPI is 8KB, so we use a larger chunk size for efficiency.
    """
    with open(file_path, "rb") as f:
        while chunk := f.read(chunk_size):
            yield chunk


def result_to_streaming_response(result: Image.Image | pathlib.Path) -> StreamingResponse:
    """Convert a PIL Image to a StreamingResponse."""
    if isinstance(result, pathlib.Path):
        return StreamingResponse(
            file_generator(result, chunk_size=65536),  # 64KB chunks
            media_type="application/octet-stream",
            headers={
                "Content-Disposition": f"attachment; filename={result.name}",
                "Content-Length": str(result.stat().st_size),
            },
        )

    elif isinstance(result, Image.Image):
        byte_arr = BytesIO()
        result.save(byte_arr, format="PNG")
        byte_arr.seek(0)
        return StreamingResponse(byte_arr, media_type="image/png")
    else:
        raise ValueError("Result must be a PIL Image or a file path.")


def run_model_in_background(model: Callable, model_inputs: list, job_id: str) -> None:
    try:
        logger.info(f"Starting job {job_id}")
        tasks_outputs[job_id] = (TaskStatus.RUNNING, None)
        result_image = model(*model_inputs)
        logger.info(f"Completed job {job_id}")
        tasks_outputs[job_id] = (TaskStatus.COMPLETED, result_image)
    except Exception as e:
        tasks_outputs[job_id] = (TaskStatus.FAILED, str(e))
        logger.info(f"Failed job {job_id}: {e}")


def check_task_status(job_id: str) -> Image.Image:
    """Check the status of a background task."""
    if job_id not in tasks_outputs:
        raise ValueError(f"Job {job_id} not found")
    status, result = tasks_outputs[job_id]
    if status == TaskStatus.FAILED:
        raise ValueError(f"Job {job_id} failed: {result}")
    if result is None or isinstance(result, str):
        raise ValueError(f"Job {job_id} is still running or has not produced a valid image yet. Status: {status}")
    return result
