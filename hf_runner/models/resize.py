from PIL import Image


def resize(
    image: Image.Image,
    height: int,
    width: int,
) -> Image.Image:
    """Resize the image to the specified height and width."""
    return image.resize((width, height), Image.Resampling.LANCZOS)
