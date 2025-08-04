from pathlib import Path

import torch
from torch.nn import Module
from torchao.quantization import int4_weight_only, int8_weight_only, quantize_

from colladraw_py.infra.logging import get_logger

logger = get_logger(__name__)


def quantize_or_load(quantize_path: Path, model: Module) -> None:
    if quantize_path.exists():
        logger.info(f"Load quantized checkpoint {quantize_path}")
        state_dict = torch.load(quantize_path)
        model.load_state_dict(state_dict, assign=True)
    else:
        logger.info(f"Quantize model and save to {quantize_path}")
        quantize_(model, int8_weight_only())
        torch.save(model.state_dict(), quantize_path)


def quantize_or_load_4b(quantize_path: Path, model: Module) -> None:
    if quantize_path.exists():
        logger.info(f"Load quantized checkpoint {quantize_path}")
        state_dict = torch.load(quantize_path)
        model.load_state_dict(state_dict, assign=True)
    else:
        logger.info(f"Quantize model and save to {quantize_path}")
        quantize_(model, int4_weight_only())
        torch.save(model.state_dict(), quantize_path)


def get_vram_available() -> int:
    """Returns the available VRAM in GB."""
    if torch.cuda.is_available():
        return torch.cuda.get_device_properties(0).total_memory // (1024**3)
    else:
        return 0
