# Dockerfile.compile
FROM rust:1.78-slim

# 確保更新並安裝所有編譯所需的套件
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    build-essential \
    libhidapi-dev \
    libsdl2-dev \
    libsdl2-ttf-dev \
    && rm -rf /var/lib/apt/lists/*

CMD ["cargo", "build", "--release"]