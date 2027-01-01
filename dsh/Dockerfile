FROM python:3.12-slim-trixie
RUN apt-get update && apt-get install -y --no-install-recommends libstdc++6 libatomic1 \
    && rm -rf /var/lib/apt/lists/*
RUN python -m pip install --no-cache-dir --only-binary=:all: deepseek-harness-sdk==0.3.0rc2
WORKDIR /opt/orin
COPY adapter.py local.yml smoke.py ./
ENV HOME=/tmp PYTHONDONTWRITEBYTECODE=1
USER 65534:65534
CMD ["python", "smoke.py"]
