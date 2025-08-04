import sys
from collections.abc import AsyncGenerator
from pathlib import Path
from typing import Literal

from endpoints import build_hunyuan3d_endpoint, build_hunyuan3d_paint_endpoint
from fastapi import FastAPI
from fastapi.concurrency import asynccontextmanager
from PIL import Image

from colladraw_py.domain import HUNYUAN3D, HUNYUAN3D_PAINT, ServingModel
from colladraw_py.infra.logging import get_logger

sys.path.insert(0, "./hy3dshape")
sys.path.insert(0, "./hy3dpaint")
from hy3dshape.pipelines import Hunyuan3DDiTFlowMatchingPipeline
from textureGenPipeline import Hunyuan3DPaintConfig, Hunyuan3DPaintPipeline
from utils.torchvision_fix import apply_fix


logger = get_logger("h3d runner")

apply_fix()

shape_pipeline = None
paint_pipeline = None
temporary_folder = Path("/tmp/temporary_files")



def generate_mesh(image: Image.Image) -> Path:
    """Generate a 3D mesh from an image."""
    global shape_pipeline
    mesh_untextured = shape_pipeline(image=image)[0]
    mesh_untextured.export(temporary_folder / "mesh.obj")
    return temporary_folder / "mesh.obj"


def generate_texture(mesh_path: Path, image: Image.Image) -> Path:
    """Generate a texture for a 3D mesh."""
    global paint_pipeline
    logger.info("Generating texture for mesh")
    _mesh_textured = paint_pipeline(mesh_path.absolute().as_posix(), image_path=image)
    logger.info("Texture generated for mesh")
    # the generated files are in /tmp
    # mesh_textured = /tmp/textured_mesh.obj 
    # other files are 
    # textured_mesh.glb  textured_mesh.obj textured_mesh.jpg  textured_mesh_metallic.jpg   white_mesh_remesh.obj
    # textured_mesh.mtl  textured_mesh_roughness.jpg
    return Path("/tmp/textured_mesh.glb")


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncGenerator:
    global shape_pipeline, paint_pipeline
    logger.info("Starting Hunyuan3D Runner lifespan")
    logger.info("Initializing flow matching pipeline")
    shape_pipeline = Hunyuan3DDiTFlowMatchingPipeline.from_pretrained("tencent/Hunyuan3D-2.1")
    logger.info("Initializing paint pipeline")
    paint_pipeline = Hunyuan3DPaintPipeline(Hunyuan3DPaintConfig(max_num_view=6, resolution=512))
    temporary_folder.mkdir(parents=True, exist_ok=True)

    logger.info("Building endpoints for Hunyuan3D")
    build_hunyuan3d_endpoint(
        app,
        model_inference=generate_mesh,
    )
    build_hunyuan3d_paint_endpoint(
        app,
        model_inference=generate_texture,
    )

    yield
    # Shutdown part
    for item in temporary_folder.iterdir():
        if not item.is_file():
            logger.warning(f"Skipping non-file item: {item}")
            continue
        item.unlink()

    temporary_folder.rmdir()


app = FastAPI(title="Hunyuan3D Runner", lifespan=lifespan)


@app.get("/models", response_model=list[ServingModel])
async def get_models() -> list[ServingModel]:
    return [HUNYUAN3D, HUNYUAN3D_PAINT]


@app.get("/health")
async def health() -> Literal[True]:
    return True


if __name__ == "__main__":
    import uvicorn

    uvicorn.run("runner:app", host="0.0.0.0", port=8000)
