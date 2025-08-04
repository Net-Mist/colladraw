import torch
from PIL import Image
from torchvision import transforms
from transformers import AutoModelForImageSegmentation

# model_name = "ZhengPeng7/BiRefNet_HR-matting"
model_name = "zhengpeng7/BiRefNet"

birefnet = None


class NotLoadedError(Exception):
    """Custom exception for when the model is not loaded."""

    pass


def load_birefnet() -> None:
    global birefnet
    # Load the model from HuggingFace if there is a GPU available
    if not torch.cuda.is_available():
        raise NotLoadedError("No GPU available, cannot load BiRefNet model.")

    birefnet = AutoModelForImageSegmentation.from_pretrained(
        model_name,
        trust_remote_code=True,
        _commit_hash="6a62b7dcfa18a3829087877fb16c8006831e4220",
    )
    # TODO not sure this is usefull, and it is a side effect...
    torch.set_float32_matmul_precision(["high", "highest"][0])
    birefnet.to("cuda")
    birefnet.eval()
    birefnet.half()


def extract_object(image: Image.Image) -> Image.Image:
    global birefnet
    # Data settings
    image_size = (1024, 1024)
    transform_image = transforms.Compose(
        [
            transforms.Resize(image_size),
            transforms.ToTensor(),
            transforms.Normalize([0.485, 0.456, 0.406], [0.229, 0.224, 0.225]),
        ]
    )

    input_images = transform_image(image).unsqueeze(0).to("cuda").half()

    # Prediction
    with torch.no_grad():
        preds = birefnet(input_images)[-1].sigmoid().cpu()
    pred = preds[0].squeeze()
    pred_pil = transforms.ToPILImage()(pred)
    mask = pred_pil.resize(image.size)
    image.putalpha(mask)
    return image
