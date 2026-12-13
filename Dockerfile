# syntax=docker/dockerfile:1
FROM python:3.14-slim-trixie AS bridge
WORKDIR /app
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
COPY --from=blankclean /bridge/requirements.txt /tmp/dependencies.txt
RUN --mount=type=bind,source=cache,target=/cache \
    if [ -d /cache/wheels ]; then export PIP_NO_INDEX=1 PIP_FIND_LINKS=/cache/wheels; fi && \
    grep -Ev '^(pyinstaller|macholib|altgraph)' /tmp/dependencies.txt >/tmp/runtime.txt && \
    pip install --no-cache-dir --disable-pip-version-check -r /tmp/runtime.txt

FROM python:3.14-slim-trixie AS frontend
WORKDIR /src
COPY --from=blankclean /ui/ desktop/ui/
COPY prepare_ui.py web/
RUN python3 web/prepare_ui.py desktop/ui ui

FROM rust:slim-trixie AS compiler
ARG TARGETARCH
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs web/
COPY --from=blankclean /src/ desktop/src/
COPY src/ web/src/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=bind,source=cache,target=/cache \
    --mount=type=cache,id=blankclean-offline-${TARGETARCH},target=/src/web/target \
    if [ -d /cache/vendor ]; then \
      mkdir -p .cargo && printf '%s\n' '[source.crates-io]' 'replace-with = "local"' '[source.local]' 'directory = "/cache/vendor"' > .cargo/config.toml && export CARGO_NET_OFFLINE=true; \
    fi && \
    cargo build --manifest-path web/Cargo.toml --locked --release -j 2 && \
    cp web/target/release/blankclean-web /src/blankclean-web

FROM bridge
ENV BC_XIAOMI_EVENTS=/app/private/xiaomi-events.json
LABEL org.opencontainers.image.source="https://github.com/Sharkboy-j/BlankCleanWeb" \
      org.opencontainers.image.title="BlankClean Web" \
      org.opencontainers.image.description="Self-hosted web controller for robot vacuums" \
      org.opencontainers.image.licenses="MIT"
COPY --from=blankclean --chown=1000:1000 /bridge/ bridge/
COPY --chmod=755 CloudBridge ./
COPY LICENSE licenses/BlankCleanWeb.txt
COPY --from=blankclean /LICENSE licenses/BlankClean.txt
COPY --from=blankclean /licenses/ licenses/
COPY --chown=1000:1000 public/ public/
COPY --from=frontend --chown=1000:1000 /src/ui/ ui/
COPY --from=compiler /src/blankclean-web ./
USER 1000:1000
ENTRYPOINT ["/app/blankclean-web"]
