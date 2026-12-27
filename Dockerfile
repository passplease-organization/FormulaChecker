FROM ghcr.io/astral-sh/uv:python3.12-bookworm-slim
WORKDIR /opt/fcheck
COPY fcheck.py indexed.py ./
ENV PYTHONUTF8=1 PYTHONDONTWRITEBYTECODE=1
USER 65532:65532
WORKDIR /data
ENTRYPOINT ["python3", "/opt/fcheck/fcheck.py"]
CMD ["version"]
