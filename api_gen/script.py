from pathlib import Path

from api_gen.fastapi_enpoint_generator import generate_fastapi_endpoints
from colladraw_py.domain import HF_MODELS, HUNYUAN3D, HUNYUAN3D_PAINT

if __name__ == "__main__":
    generate_fastapi_endpoints(HF_MODELS, Path("hf_runner/endpoints.py"))
    generate_fastapi_endpoints([HUNYUAN3D, HUNYUAN3D_PAINT], Path("runners/Hunyuan3D-2.1/endpoints.py"))
