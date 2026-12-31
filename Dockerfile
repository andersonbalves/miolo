# syntax=docker/dockerfile:1

# Panel: the same pnpm lockfile and front build used by `task front:build`.
FROM node:24-bookworm-slim AS panel
WORKDIR /src
RUN corepack enable
COPY package.json pnpm-workspace.yaml pnpm-lock.yaml ./
COPY front ./front
COPY acceptance/package.json ./acceptance/package.json
RUN --mount=type=cache,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile --filter @miolo/front... \
    && pnpm --dir front run build

# Server: the locked workspace, built once per layer cache.
FROM rust:1-slim-bookworm AS server
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY back ./back
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --locked --release -p miolo-server --bin miolo-server \
    && cp target/release/miolo-server /miolo-server

# Runtime: binary and panel only, without build tools, running as a non-root user.
FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --home-dir /var/lib/miolo miolo \
    && mkdir -p /var/lib/miolo \
    && chown miolo:miolo /var/lib/miolo
COPY --from=server /miolo-server /opt/miolo/miolo-server
COPY --from=panel /src/front/dist /opt/miolo/panel
ENV RAG__STORAGE__DATABASE_PATH=/var/lib/miolo/data/lancedb \
    RAG__STORAGE__DOCUMENTS_PATH=/var/lib/miolo/data/documents
USER miolo
WORKDIR /var/lib/miolo
VOLUME ["/var/lib/miolo"]
ENTRYPOINT ["/opt/miolo/miolo-server"]
