# note : devel is needed to compile some custom layers
FROM pytorch/pytorch:2.7.0-cuda12.8-cudnn9-devel
# FROM nvidia/cuda:12.4.1-devel-ubuntu22.04

RUN apt update && apt install -y \
    wget \
    vim \
    git \
    libgl1-mesa-glx \
    libglib2.0-0 \
    libsm6 \
    libxext6 \
    libxrender-dev \
    libxi6 \
    libxkbcommon-x11-dev

WORKDIR /workspace
RUN git clone https://github.com/Tencent-Hunyuan/Hunyuan3D-2.1.git && \
    cd Hunyuan3D-2.1 && \
    git checkout 84e97834c0c142784c54a8fc2b2f461975c89dd7
WORKDIR /workspace/Hunyuan3D-2.1

COPY runners/Hunyuan3D-2.1/requirements_patch requirements_patch
RUN git apply requirements_patch

RUN pip install -r requirements.txt

ENV TORCH_CUDA_ARCH_LIST="6.0;6.1;7.0;7.5;8.0;8.6;8.9;9.0"
RUN cd hy3dpaint/custom_rasterizer && pip install -e .

RUN cd hy3dpaint/DifferentiableRenderer && bash compile_mesh_painter.sh
RUN wget https://github.com/xinntao/Real-ESRGAN/releases/download/v0.1.0/RealESRGAN_x4plus.pth -P ckpt

COPY colladraw_py colladraw_py
COPY runners/Hunyuan3D-2.1/runner.py runner.py
COPY runners/Hunyuan3D-2.1/endpoints.py endpoints.py