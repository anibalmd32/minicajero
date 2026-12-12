# syntax=docker/dockerfile:1

FROM oven/bun:1.3.14 AS build
WORKDIR /src
COPY package.json bun.lock ./
COPY apps/client/package.json apps/client/package.json
COPY tools/check-rules/package.json tools/check-rules/package.json
COPY tools/e2e-api/package.json tools/e2e-api/package.json
COPY tools/realtime-probe/package.json tools/realtime-probe/package.json
COPY tools/seed-demo/package.json tools/seed-demo/package.json
RUN bun install --frozen-lockfile --ignore-scripts
COPY apps/client apps/client
ARG ANDROID_CERT_SHA256=""
ENV PUBLIC_API_URL="" ANDROID_CERT_SHA256=${ANDROID_CERT_SHA256}
RUN cd apps/client && bun --bun astro build

FROM caddy:2-alpine
COPY infra/deploy/Caddyfile /etc/caddy/Caddyfile
COPY --from=build /src/apps/client/dist /srv
EXPOSE 80
