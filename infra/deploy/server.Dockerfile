# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS build
WORKDIR /src
ENV SQLX_OFFLINE=true CARGO_INCREMENTAL=0
COPY Cargo.toml Cargo.lock ./
COPY .cargo .cargo
COPY crates crates
COPY apps/server apps/server
COPY apps/client/src-tauri apps/client/src-tauri
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p minicajero-server --bins \
    && mkdir -p /out \
    && cp target/release/minicajero-server target/release/mc-admin /out/

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin minicajero
COPY --from=build /out/minicajero-server /out/mc-admin /usr/local/bin/
USER minicajero
ENV MC_ENV=production MC_PORT=4100
EXPOSE 4100
HEALTHCHECK --interval=10s --timeout=3s --start-period=20s --retries=5 \
    CMD curl -fsS http://127.0.0.1:4100/api/v1/health || exit 1
CMD ["minicajero-server"]
