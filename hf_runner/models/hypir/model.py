import random

import torchvision.transforms as transforms
from accelerate.utils import set_seed
from PIL import Image

from hf_runner.models.hypir.enhancer import SD2Enhancer

to_tensor = transforms.ToTensor()
model = None


def process(
    image: Image.Image,
    prompt: str,
    upscale: int,
    patch_size: int,
    stride: int,
    seed: int,
):
    if seed == -1:
        seed = random.randint(0, 2**32 - 1)
    set_seed(seed)
    image = image.convert("RGB")

    image_tensor = to_tensor(image).unsqueeze(0)
    pil_image = model.enhance(
        lq=image_tensor,
        prompt=prompt,
        upscale=upscale,
        patch_size=patch_size,
        stride=stride,
        return_type="pil",
    )[0]

    return pil_image, f"Success! :)\nUsed prompt: {prompt}"


def load_hypir_model() -> None:
    global model
    model = SD2Enhancer(
        base_model_path="stabilityai/stable-diffusion-2-1-base",
        weight_path="HYPIR_sd2.pth",
        lora_modules=[
            "to_k",
            "to_q",
            "to_v",
            "to_out.0",
            "conv",
            "conv1",
            "conv2",
            "conv_shortcut",
            "conv_out",
            "proj_in",
            "proj_out",
            "ff.net.2",
            "ff.net.0.proj",
        ],
        lora_rank=256,
        model_t=200,
        coeff_t=200,
        device="cuda",
    )
    model.init_models()


def hypir_inference(image: Image.Image, prompt: str) -> Image.Image:
    upscale = 4  # value between 1 and 8
    patch_size = 512  # between 512 and 1024
    stride = 256  # between 256 and 1024
    seed = -1
    # DEFAULT_PROMPT = "Provide a detailed description of this image without exceeding 100 words and without line breaks."

    return process(image, prompt, upscale, patch_size, stride, seed)[0]
