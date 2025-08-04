from dataclasses import dataclass
from enum import StrEnum

from pydantic import BaseModel


class ColladrawType(StrEnum):
    """A simple enum to represent Colladraw types."""

    # Simple types
    RGB_IMAGE = "rgb_image"
    RGBA_IMAGE = "rgba_image"
    GRAYSCALE_IMAGE = "grayscale_image"
    TEXT = "text"
    AUDIO = "audio"
    VIDEO = "video"
    BINARY_MASK_IMAGE = "binary_mask_image"
    DEPTH_MAP = "depth_map"
    INTEGER = "integer"
    REAL = "real"

    # 3D mesh
    MESH = "mesh"
    TEXTURED_MESH = "textured_mesh"

    # Composite types
    RGB_IMAGE_LIST = "rgb_image_list"
    RGBA_IMAGE_LIST = "rgba_image_list"

    def to_python_type(self) -> str:
        """Convert Colladraw type to FastAPI type."""
        if self.value.endswith("_image"):
            return "Image.Image"
        if self == ColladrawType.TEXT:
            return "str"
        if self == ColladrawType.INTEGER:
            return "int"
        if self == ColladrawType.REAL:
            return "float"
        if self.value.endswith("mesh"):
            return "pathlib.Path"
        raise ValueError(f"Unsupported Colladraw type: {self.value}")


class ServingModel(BaseModel):
    """A model representing model served by a runner in Colladraw."""

    name: str

    # implementation note: dictionary order is guaranteed to be insertion order since python 3.7.
    inputs: dict[str, ColladrawType]
    output_type: ColladrawType


@dataclass
class RunnerStatus:
    url: str
    healthy: bool
    models: list[ServingModel]

    def serve_model(self, model_name: str) -> bool:
        """Check if the runner serves a specific model."""
        return any(model.name == model_name for model in self.models)


HUNYUAN3D = ServingModel(
    name="hunyuan3d",
    inputs={"image": ColladrawType.RGB_IMAGE},
    output_type=ColladrawType.MESH,
)

HUNYUAN3D_PAINT = ServingModel(
    name="hunyuan3d_paint",
    inputs={
        "mesh": ColladrawType.MESH,
        "image": ColladrawType.RGB_IMAGE,
    },
    output_type=ColladrawType.TEXTURED_MESH,
)

# This model is used to represent a fake model for testing purposes.
# It is not intended for production use.
FAKE_KONTEXT = ServingModel(
    name="fake_kontext",
    inputs={"input_image": ColladrawType.RGB_IMAGE, "input_text": ColladrawType.TEXT},
    output_type=ColladrawType.RGB_IMAGE,
)

FLUX_KONTEXT = ServingModel(
    name="flux_kontext",
    inputs={"input_image": ColladrawType.RGB_IMAGE, "input_text": ColladrawType.TEXT},
    output_type=ColladrawType.RGB_IMAGE,
)

FLUX_KONTEXT_INPAINT = ServingModel(
    name="flux_kontext_inpaint",
    inputs={
        "input_image": ColladrawType.RGB_IMAGE,
        "input_mask": ColladrawType.BINARY_MASK_IMAGE,
        "input_text": ColladrawType.TEXT,
    },
    output_type=ColladrawType.RGB_IMAGE,
)

BIREFNET = ServingModel(
    name="birefnet",
    inputs={"input_image": ColladrawType.RGB_IMAGE},
    output_type=ColladrawType.RGBA_IMAGE,
)

AURA_SR = ServingModel(
    name="aura_sr",
    inputs={"input_image": ColladrawType.RGB_IMAGE},
    output_type=ColladrawType.RGB_IMAGE,
)

HYPIR = ServingModel(
    name="hypir",
    inputs={
        "input_image": ColladrawType.RGB_IMAGE,
        "input_text": ColladrawType.TEXT,
    },
    output_type=ColladrawType.RGB_IMAGE,
)

TO_GRAYSCALE = ServingModel(
    name="to_grayscale", inputs={"input_image": ColladrawType.RGB_IMAGE}, output_type=ColladrawType.GRAYSCALE_IMAGE
)

CONCAT = ServingModel(
    name="concat",
    inputs={"image1": ColladrawType.RGB_IMAGE, "image2": ColladrawType.RGB_IMAGE, "axis": ColladrawType.INTEGER},
    output_type=ColladrawType.RGB_IMAGE,
)

RESIZE = ServingModel(
    name="resize",
    inputs={"input_image": ColladrawType.RGB_IMAGE, "height": ColladrawType.INTEGER, "width": ColladrawType.INTEGER},
    output_type=ColladrawType.RGB_IMAGE,
)

HF_MODELS = [
    FAKE_KONTEXT,
    FLUX_KONTEXT,
    FLUX_KONTEXT_INPAINT,
    BIREFNET,
    TO_GRAYSCALE,
    CONCAT,
    RESIZE,
    AURA_SR,
    HYPIR,
]
