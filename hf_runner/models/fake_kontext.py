from PIL import Image

from colladraw_py.infra.logging import get_logger

logger = get_logger("hf_runner.fake_kontext")


def fake_kontext(image: Image.Image, text: str) -> Image.Image:
    """A fake model that simulates processing an image with a text prompt.

    This is used for testing purposes and does not perform any real inference.
    """
    logger.info(f"Fake model called with text: {text}")
    return image  # Return the input image unchanged
