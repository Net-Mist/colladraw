import numpy as np
from PIL import Image


def concat_2(image1: Image.Image, image2: Image.Image, axis: int) -> Image.Image:
    return concat(imgs=[image1, image2], axis=axis)


def concat(imgs: list[Image.Image], axis: int) -> Image.Image:
    """Concatenate a list of images along a specified axis.

    Args:
        imgs: List of PIL Image objects to concatenate.
        axis: Axis along which to concatenate. 0 for vertical, 1 for horizontal.

    Returns:
        Image.Image: Concatenated image.
    """
    if not imgs:
        raise ValueError("The list of images is empty.")

    # Convert images to numpy arrays
    arrays = [np.array(img) for img in imgs]

    # Concatenate arrays along the specified axis
    concatenated_array = np.concatenate(arrays, axis=axis)

    # Convert back to PIL Image
    return Image.fromarray(concatenated_array)


def concat_batch(imgs: list[list[Image.Image]], axis: int) -> list[Image.Image]:
    """Concatenate batches of images along a specified axis."""
    return [concat(batch, axis) for batch in imgs]
