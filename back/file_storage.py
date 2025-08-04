import uuid
from io import BufferedReader
from pathlib import Path

from fastapi import FastAPI, HTTPException, UploadFile
from fastapi.responses import FileResponse
from pydantic import BaseModel

from colladraw_py.infra.logging import get_logger

logger = get_logger("file_storage")
UPLOADS_DIR = Path("uploads")


def setup_file_storage() -> None:
    global UPLOADS_DIR
    UPLOADS_DIR.mkdir(parents=True, exist_ok=True)


def save_file(filename: str, content: bytes) -> str:
    global UPLOADS_DIR
    file_extension = Path(filename).suffix
    base_filename = Path(filename).stem
    unique_filename = f"{base_filename}_{uuid.uuid4()}{file_extension}"
    file_path = UPLOADS_DIR / unique_filename

    with open(file_path, "wb") as buffer:
        buffer.write(content)

    return unique_filename


def load_file(filename: str) -> BufferedReader:
    global UPLOADS_DIR
    file_path = UPLOADS_DIR / filename
    if not file_path.exists():
        raise FileNotFoundError(f"{filename} not found in file storage")
    return open(file_path, "rb")


class UploadResult(BaseModel):
    filename: str
    url: str


def set_file_storage_endpoints(app: FastAPI) -> None:
    setup_file_storage()

    @app.post("/upload")
    async def upload_file(file: UploadFile) -> UploadResult:
        content_type = file.content_type

        if not content_type:
            raise HTTPException(status_code=400, detail="File must have a content type")
        logger.info(f"Received file with content type: {content_type}")
        # if not content_type.startswith(ASSET_TYPE_TO_CONTENT_TYPE[asset_type]):
        #     raise HTTPException(status_code=400, detail=f"File must be a {asset_type}")

        filename = file.filename
        if not filename:
            raise HTTPException(status_code=400, detail="File must have a filename")
        logger.info(f"Received file with filename: {filename}")
        content = await file.read()
        unique_filename = save_file(filename, content)

        return UploadResult(
            filename=unique_filename,
            url=f"/files/{unique_filename}",
        )

    @app.get("/files/{filename}")
    async def serve_file(filename: str) -> FileResponse:
        file_path = UPLOADS_DIR / filename
        if not file_path.exists():
            raise HTTPException(status_code=404, detail=f"{filename} not found")
        return FileResponse(file_path)
