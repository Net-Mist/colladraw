# https://huggingface.co/docs/diffusers/main/api/pipelines/flux#optimize
from pathlib import Path
from typing import Self

import torch
from diffusers import (
    AutoencoderKL,
    FluxControlNetModel,
    FluxControlNetPipeline,
    FluxKontextInpaintPipeline,
    FluxKontextPipeline,
    FluxPipeline,
    FluxTransformer2DModel,
)
from diffusers import BitsAndBytesConfig as DiffusersBitsAndBytesConfig
from diffusers import TorchAoConfig as DiffusersTorchAoConfig
from diffusers.hooks import apply_group_offloading
from diffusers.models import FluxMultiControlNetModel
from PIL import Image
from transformers import BitsAndBytesConfig as BitsAndBytesConfig
from transformers import CLIPTextModel, T5EncoderModel
from transformers import TorchAoConfig as TransformersTorchAoConfig

from colladraw_py.infra.logging import get_logger
from colladraw_py.infra.pytorch import quantize_or_load, quantize_or_load_4b

logger = get_logger(__name__)


FLUX_DEV_MODEL_ID = "black-forest-labs/FLUX.1-dev"
FLUX_KONTEXT_MODEL_ID = "black-forest-labs/FLUX.1-Kontext-dev"


def load_flux_models(
    base_model: str, quantize_path: Path
) -> tuple[FluxTransformer2DModel, CLIPTextModel, T5EncoderModel, AutoencoderKL]:
    quantize_path.mkdir(parents=True, exist_ok=True)

    logger.info("Load transformer")
    transformer = FluxTransformer2DModel.from_pretrained(
        base_model, subfolder="transformer", torch_dtype=torch.bfloat16
    )
    quantize_or_load(quantize_path / "transformer.pt", transformer)

    logger.info("Load text encoder")
    text_encoder = CLIPTextModel.from_pretrained(base_model, subfolder="text_encoder", torch_dtype=torch.bfloat16)
    quantize_or_load(quantize_path / "text_encoder.pt", text_encoder)

    logger.info("Load text encoder 2")
    text_encoder_2 = T5EncoderModel.from_pretrained(base_model, subfolder="text_encoder_2", torch_dtype=torch.bfloat16)
    quantize_or_load(quantize_path / "text_encoder_2.pt", text_encoder_2)

    logger.info("Load VAE")
    vae = AutoencoderKL.from_pretrained(base_model, subfolder="vae", torch_dtype=torch.bfloat16)
    quantize_or_load(quantize_path / "vae.pt", vae)
    return transformer, text_encoder, text_encoder_2, vae


def get_flux_pipeline(base_model: str, quantize_path: Path) -> FluxPipeline:
    transformer, text_encoder, text_encoder_2, vae = load_flux_models(base_model, quantize_path)

    pipeline = FluxPipeline.from_pretrained(
        base_model,
        transformer=transformer,
        vae=vae,
        text_encoder=text_encoder,
        text_encoder_2=text_encoder_2,
        torch_dtype=torch.bfloat16,
    )  # .to("cuda")
    pipeline.enable_model_cpu_offload()
    return pipeline


def get_flux_controlnet_union_pipeline(
    base_model: str, quantize_path: Path, controlnet_model_union: str
) -> FluxControlNetPipeline:
    # code from https://huggingface.co/Shakker-Labs/FLUX.1-dev-ControlNet-Union-Pro
    controlnet_union = FluxControlNetModel.from_pretrained(controlnet_model_union, torch_dtype=torch.bfloat16)
    quantize_or_load(quantize_path / "controlnet_union.pt", controlnet_union)

    controlnet = FluxMultiControlNetModel([controlnet_union])

    transformer, text_encoder, text_encoder_2, vae = load_flux_models(base_model, quantize_path)

    pipeline = FluxControlNetPipeline.from_pretrained(
        base_model,
        transformer=transformer,
        vae=vae,
        text_encoder=text_encoder,
        text_encoder_2=text_encoder_2,
        controlnet=controlnet,
        torch_dtype=torch.bfloat16,
    )
    pipeline.enable_model_cpu_offload()
    # pipeline.to("cuda")
    return pipeline


def get_flux_controlnet_union_2_pipeline(base_model: str, quantize_path: Path) -> FluxControlNetPipeline:
    # code from
    # - https://huggingface.co/Shakker-Labs/FLUX.1-dev-ControlNet-Union-Pro-2.0
    # - https://huggingface.co/ABDALLALSWAITI/FLUX.1-dev-ControlNet-Union-Pro-2.0-fp8

    controlnet_model_union_fp8 = "Shakker-Labs/FLUX.1-dev-ControlNet-Union-Pro-2.0"
    controlnet = FluxControlNetModel.from_pretrained(controlnet_model_union_fp8, torch_dtype=torch.bfloat16)
    quantize_or_load(quantize_path / "controlnet_union_2.pt", controlnet)

    transformer, text_encoder, text_encoder_2, vae = load_flux_models(base_model, quantize_path)

    pipeline = FluxControlNetPipeline.from_pretrained(
        base_model,
        transformer=transformer,
        vae=vae,
        text_encoder=text_encoder,
        text_encoder_2=text_encoder_2,
        controlnet=controlnet,
        torch_dtype=torch.bfloat16,
    )
    pipeline.enable_model_cpu_offload()
    # pipeline.to("cuda")
    return pipeline


# def get_flux_kontext(base_model: str, quantize_path: Path) -> FluxKontextPipeline:
#     vae = AutoencoderKL.from_pretrained(base_model, subfolder="vae", torch_dtype=torch.bfloat16)
#     quantize_or_load(quantize_path / "vae.pt", vae)

#     text_encoder = CLIPTextModel.from_pretrained(base_model, subfolder="text_encoder", torch_dtype=torch.bfloat16)
#     quantize_or_load(quantize_path / "text_encoder.pt", text_encoder)

#     text_encoder_2 = T5EncoderModel.from_pretrained(base_model, subfolder="text_encoder_2", torch_dtype=torch.bfloat16)
#     quantize_or_load(quantize_path / "text_encoder_2.pt", text_encoder_2)

#     transformer = FluxTransformer2DModel.from_pretrained(
#         base_model, subfolder="transformer", torch_dtype=torch.bfloat16
#     )
#     quantize_or_load(quantize_path / "transformer.pt", transformer)

#     pipe = FluxKontextPipeline.from_pretrained(
#         base_model,
#         vae=vae,
#         text_encoder=text_encoder,
#         text_encoder_2=text_encoder_2,
#         transformer=transformer,
#         torch_dtype=torch.bfloat16,
#     )
#     # pipe.to("cuda")
#     return pipe


flux_model = None


def load_flux_kontext() -> None:
    global flux_model
    base_model = "black-forest-labs/FLUX.1-Kontext-dev"
    quantize_path = Path(".quantized_model/flux_kontext_8b")
    flux_model = get_flux_kontext(base_model, quantize_path)
    # flux_model.enable_model_cpu_offload()
    logger.info("Flux model loaded and ready for inference.")


def load_flux_kontext_4b() -> None:
    global flux_model
    base_model = "black-forest-labs/FLUX.1-Kontext-dev"
    quantize_path = Path(".quantized_model/flux_kontext_4b")
    quantize_path.mkdir(parents=True, exist_ok=True)
    flux_model = get_flux_kontext(base_model, quantize_path)
    # flux_model.enable_model_cpu_offload()
    logger.info("Flux model loaded and ready for inference.")


def load_lora(lora_path: Path) -> None:
    global flux_model
    file_name = lora_path.name
    file_folder = lora_path.parent

    flux_model.load_lora_weights(
        file_folder.absolute().as_posix(),
        weight_name=file_name,
        adapter_name="adapter",
    )


def flux_inference(image: Image.Image, prompt: str) -> Image.Image:
    global flux_model
    if flux_model is None:
        raise ValueError("Flux model is not loaded. Call load_flux_kontext() first.")

    return flux_model(image=image, prompt=prompt, guidance_scale=2.5).images[0]


def load_flux_kontext_inpaint() -> None:
    global flux_model
    flux_model = FluxKontextInpaintPipeline.from_pretrained(
        "black-forest-labs/FLUX.1-Kontext-dev", torch_dtype=torch.bfloat16
    )
    flux_model.to("cuda")


def flux_kontext_inpaint_inference(image: Image.Image, mask: Image.Image, prompt: str) -> Image.Image:
    global flux_model
    if not isinstance(flux_model, FluxKontextInpaintPipeline):
        raise ValueError("Flux Kontext Inpaint model is not loaded.")
    return flux_model(prompt=prompt, image=image, mask_image=mask, strength=1.0).images[0]


def _set_group_offloading(flux_pipeline: FluxPipeline) -> None:
    flux_pipeline.transformer.enable_group_offload(
        onload_device=torch.device("cuda"), offload_device=torch.device("cpu"), offload_type="leaf_level"
    )
    flux_pipeline.vae.enable_group_offload(
        onload_device=torch.device("cuda"), offload_device=torch.device("cpu"), offload_type="leaf_level"
    )

    #     apply_group_offloading(
    #         flux_pipeline.transformer,
    #         offload_type="leaf_level",
    #         offload_device=torch.device("cpu"),
    #         onload_device=torch.device("cuda"),
    #         # use_stream=True,
    #     )
    apply_group_offloading(
        flux_pipeline.text_encoder,
        offload_device=torch.device("cpu"),
        onload_device=torch.device("cuda"),
        offload_type="leaf_level",
        # offload_type="block_level", num_blocks_per_group=2 # TODO to test
        # use_stream=True,
    )
    apply_group_offloading(
        flux_pipeline.text_encoder_2,
        offload_device=torch.device("cpu"),
        onload_device=torch.device("cuda"),
        offload_type="leaf_level",
        # use_stream=True,
    )


#     apply_group_offloading(
#         flux_pipeline.vae,
#         offload_device=torch.device("cpu"),
#         onload_device=torch.device("cuda"),
#         offload_type="leaf_level",
#         # use_stream=True,
#     )


class FluxBuilder:
    """Builder pattern for Flux models."""

    def __init__(self):
        self.kontext = False
        self.group_offloading = False
        self.cpu_offload = False
        self.quantize_8b = False
        self.quantize_4b = False
        self.quantize_8b_bnb = False
        self.sequential_cpu_offload = False
        self.compile = False

    def with_kontext(self) -> Self:
        self.kontext = True
        return self

    def with_group_offloading(self) -> Self:
        self.group_offloading = True
        return self

    def with_sequential_cpu_offload(self) -> Self:
        self.sequential_cpu_offload = True
        return self

    def with_cpu_offload(self) -> Self:
        self.cpu_offload = True
        return self

    def with_quantize_8b(self) -> Self:
        self.quantize_8b = True
        return self

    def with_quantize_4b(self) -> Self:
        self.quantize_4b = True
        return self

    def with_quantize_8b_bnb(self) -> Self:
        self.quantize_8b_bnb = True
        return self

    def with_compile(self) -> Self:
        self.compile = True
        return self

    def _get_flux_components(self) -> tuple[FluxTransformer2DModel, CLIPTextModel, T5EncoderModel, AutoencoderKL]:
        quantization_config_diffusers = None
        quantization_config_transformers = None
        if self.quantize_8b_bnb:
            # TODO: restore BnB quantization
            quantization_config = BitsAndBytesConfig(load_in_8bit=True)
        elif self.quantize_8b:
            # see doc: https://huggingface.co/docs/diffusers/quantization/torchao
            quantization_config_diffusers = DiffusersTorchAoConfig("int8wo")
            quantization_config_transformers = TransformersTorchAoConfig("int8_weight_only")
        elif self.quantize_4b:
            quantization_config_diffusers = DiffusersTorchAoConfig("int4wo")
            quantization_config_transformers = TransformersTorchAoConfig("int4_weight_only")

        base_model = FLUX_KONTEXT_MODEL_ID if self.kontext else FLUX_DEV_MODEL_ID

        text_encoder_2 = T5EncoderModel.from_pretrained(
            base_model,
            subfolder="text_encoder_2",
            quantization_config=quantization_config_transformers,
            torch_dtype=torch.bfloat16,
        )

        transformer = FluxTransformer2DModel.from_pretrained(
            base_model,
            subfolder="transformer",
            quantization_config=quantization_config_diffusers,
            torch_dtype=torch.bfloat16,
        )

        vae = AutoencoderKL.from_pretrained(
            base_model,
            subfolder="vae",
            torch_dtype=torch.bfloat16,
        )
        text_encoder = CLIPTextModel.from_pretrained(
            base_model,
            subfolder="text_encoder",
            torch_dtype=torch.bfloat16,
        )
        return transformer, text_encoder, text_encoder_2, vae

    def build(self) -> None:
        global flux_model
        base_model = FLUX_KONTEXT_MODEL_ID

        transformer, text_encoder, text_encoder_2, vae = self._get_flux_components()
        # print("compile text_encoder")
        # text_encoder.compile()
        # print("compile transformer")
        # transformer.compile()
        # print("compile text_encoder_2")
        # text_encoder_2.compile()
        # print("compile vae")
        # vae.compile()
        # # quantize if needed
        # if self.quantize_8b and self.quantize_4b:
        #     raise ValueError("Cannot quantize to both 8B and 4B. Choose one.")
        # if self.quantize_8b:
        #     quantize_path = Path(".quantized_model/flux_kontext_8b")
        #     quantize_path.mkdir(parents=True, exist_ok=True)
        #     quantize_or_load(quantize_path / "transformer.pt", transformer)
        #     quantize_or_load(quantize_path / "text_encoder.pt", text_encoder)
        #     quantize_or_load(quantize_path / "text_encoder_2.pt", text_encoder_2)
        #     quantize_or_load(quantize_path / "vae.pt", vae)
        # if self.quantize_4b:
        #     quantize_path = Path(".quantized_model/flux_kontext_4b")
        #     quantize_path.mkdir(parents=True, exist_ok=True)
        #     quantize_or_load_4b(quantize_path / "transformer.pt", transformer)
        #     quantize_or_load_4b(quantize_path / "text_encoder.pt", text_encoder)
        #     quantize_or_load_4b(quantize_path / "text_encoder_2.pt", text_encoder_2)
        #     quantize_or_load_4b(quantize_path / "vae.pt", vae)

        # device_map = "balanced" if self.quantize_8b_bb or self.quantize_8b else None
        device_map = None
        pipe: FluxKontextPipeline = FluxKontextPipeline.from_pretrained(
            base_model,
            vae=vae,
            text_encoder=text_encoder,
            text_encoder_2=text_encoder_2,
            transformer=transformer,
            torch_dtype=torch.bfloat16,
            device_map=device_map,
        )

        if self.group_offloading and self.cpu_offload:
            raise ValueError("Cannot use both group offloading and CPU offloading. Choose one.")
        if self.group_offloading:
            _set_group_offloading(pipe)
        elif self.cpu_offload:
            pipe.enable_model_cpu_offload()
        elif self.sequential_cpu_offload:
            pipe.enable_sequential_cpu_offload()
        else:
            pipe.to("cuda")

        if self.compile:
            pipe.transformer = torch.compile(pipe.transformer, mode="max-autotune", fullgraph=True)

        flux_model = pipe
