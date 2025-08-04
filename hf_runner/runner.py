from collections.abc import AsyncGenerator
from pathlib import Path
from typing import Literal

from fastapi import FastAPI
from fastapi.concurrency import asynccontextmanager

from colladraw_py.domain import (
    AURA_SR,
    BIREFNET,
    CONCAT,
    FAKE_KONTEXT,
    FLUX_KONTEXT,
    HYPIR,
    RESIZE,
    TO_GRAYSCALE,
    ServingModel,
)
from colladraw_py.infra.logging import get_logger
from colladraw_py.infra.pytorch import get_vram_available
from hf_runner.endpoints import (
    build_aura_sr_endpoint,
    build_birefnet_endpoint,
    build_concat_endpoint,
    build_fake_kontext_endpoint,
    build_flux_kontext_endpoint,
    build_flux_kontext_inpaint_endpoint,
    build_hypir_endpoint,
    build_resize_endpoint,
    build_to_grayscale_endpoint,
)
from hf_runner.image_segmentation import extract_object, load_birefnet
from hf_runner.models.aura_sr import aura_sr_inference, load_aura_sr
from hf_runner.models.concat import concat_2
from hf_runner.models.fake_kontext import fake_kontext
from hf_runner.models.flux import (
    FluxBuilder,
    flux_inference,
    flux_kontext_inpaint_inference,
    load_flux_kontext_inpaint,
    load_lora,
)
from hf_runner.models.grayscale import to_grayscale
from hf_runner.models.hypir.model import hypir_inference, load_hypir_model
from hf_runner.models.resize import resize

logger = get_logger("hf_runner")

FLUX_INPAINT = False
LORA_PATH = Path(
    "/home/siooss/workspace/ai-toolkit/output/tala_flux_kontext_lora_70/tala_flux_kontext_lora_70.safetensors"
)

LOADED_MODELS = []


@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncGenerator:
    global LOADED_MODELS

    # Startup part
    vram = get_vram_available()
    if vram > 40:
        logger.info("Lot if VRAM available, loading all models without quantization nor offloading")
        load_aura_sr()
        build_aura_sr_endpoint(app, aura_sr_inference)
        LOADED_MODELS.append(AURA_SR)
        load_hypir_model()
        build_hypir_endpoint(app, hypir_inference)
        LOADED_MODELS.append(HYPIR)
        load_birefnet()
        build_birefnet_endpoint(app, extract_object)
        LOADED_MODELS.append(BIREFNET)
        FluxBuilder().with_kontext().build()
        build_flux_kontext_endpoint(app, flux_inference)
        LOADED_MODELS.append(FLUX_KONTEXT)

        # TODO improve
        # load_lora(LORA_PATH)
    elif vram > 17:
        logger.info("Load BiRefNet model and Flux model with 8b quantization and CPU offloading")
        load_birefnet()
        build_birefnet_endpoint(app, extract_object)
        FluxBuilder().with_kontext().with_quantize_8b().with_cpu_offload().build()
        build_flux_kontext_endpoint(app, flux_inference)
        # TODO improve
        # load_lora(LORA_PATH)
    elif vram > 5:
        logger.info("Load Flux model with 8b quantization and sequential CPU offloading")
        FluxBuilder().with_kontext().with_quantize_8b().with_sequential_cpu_offload().build()
        build_flux_kontext_endpoint(app, flux_inference)
    if FLUX_INPAINT:
        logger.info("Load Flux Inpaint model")
        load_flux_kontext_inpaint()
        load_lora(LORA_PATH)
        build_flux_kontext_inpaint_endpoint(app, flux_kontext_inpaint_inference)

    build_to_grayscale_endpoint(app, to_grayscale)
    LOADED_MODELS.append(TO_GRAYSCALE)
    build_concat_endpoint(app, concat_2)
    LOADED_MODELS.append(CONCAT)
    build_resize_endpoint(app, resize)
    LOADED_MODELS.append(RESIZE)
    build_fake_kontext_endpoint(app, fake_kontext)
    LOADED_MODELS.append(FAKE_KONTEXT)

    yield
    # Shutdown part


app = FastAPI(title="HuggingFace Runner", lifespan=lifespan)


@app.get("/models", response_model=list[ServingModel])
async def get_models() -> list[ServingModel]:
    return LOADED_MODELS


@app.get("/health")
async def health() -> Literal[True]:
    return True


# Run the FastAPI app using uvicorn
# To run the server, use the command: uvicorn hf_runner.runner:app --reload --host 0.0.0.0
# This will start the server on http://localhost:8000

if __name__ == "__main__":
    import uvicorn

    uvicorn.run("hf_runner.runner:app", host="0.0.0.0", port=8000)
