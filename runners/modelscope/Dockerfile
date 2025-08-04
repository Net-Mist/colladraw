FROM python:3.12-slim

WORKDIR /workspace

# Install system dependencies
RUN apt-get update && apt-get install -y \
    git \
    curl \
    libglib2.0-0 \
    libsm6 \
    libxrender1 \
    libxext6 \
    ffmpeg \
    && rm -rf /var/lib/apt/lists/*

# # Install modelscope and common dependencies
RUN pip install --no-cache-dir \
    modelscope \
    datasets \
    opencv-python \
    filelock \
    torch \
    packaging \
    addict \
    "datasets>=3.0.0,<=3.6.0"  \
    pillow \
    matplotlib \
    simplejson \
    "mmcv<2.0.0" \
    torchvision \
    mmdet
    # "mmdet<2.0.0"
    
    #     transformers \
# RUN pip install modelscope[cv] -f https://modelscope.oss-cn-beijing.aliyuncs.com/releases/repo.html

# Set environment variables
ENV PYTHONPATH=/workspace
ENV MODELSCOPE_CACHE=/root/.cache/modelscope

EXPOSE 8000

CMD ["bash"]
