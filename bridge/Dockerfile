# The faderz-bridge image: the binary and the licences of the Rust crates
# built into it (THIRD-PARTY.txt). Built from the repository root with
# -f bridge/Dockerfile; bridge/Dockerfile.dockerignore keeps the context
# to the bridge and the licence.

# cargo-about in a stage of its own, so that it builds while the bridge
# does.
FROM ghcr.io/danielclasen/samplez-builder:latest@sha256:d7133a4fae3935bd022a07b9eaa9d0f37752a666ec25e99d6e5687fbc12ce47e AS about
# crates.io downloads over HTTP/2 fail with "Error in the HTTP2 framing
# layer" on the CI runners now and then; HTTP/1.1 with more retries does not.
ENV CARGO_HTTP_MULTIPLEXING=false CARGO_NET_RETRY=10

SHELL ["/bin/bash", "-euo", "pipefail", "-c"]

# renovate: datasource=crate depName=cargo-about
ARG CARGO_ABOUT_VERSION=0.9.3
# Caps cargo's parallel jobs when set.
ARG CARGO_BUILD_JOBS

RUN --mount=type=cache,id=cargo-about-registry,target=/usr/local/cargo/registry \
    cargo install --locked --root /opt/cargo-about --features cli \
      ${CARGO_BUILD_JOBS:+--jobs "$CARGO_BUILD_JOBS"} \
      "cargo-about@${CARGO_ABOUT_VERSION}" \
 && /opt/cargo-about/bin/cargo-about --version

FROM ghcr.io/danielclasen/samplez-builder:latest@sha256:d7133a4fae3935bd022a07b9eaa9d0f37752a666ec25e99d6e5687fbc12ce47e AS build
# crates.io downloads over HTTP/2 fail with "Error in the HTTP2 framing
# layer" on the CI runners now and then; HTTP/1.1 with more retries does not.
ENV CARGO_HTTP_MULTIPLEXING=false CARGO_NET_RETRY=10

SHELL ["/bin/bash", "-euo", "pipefail", "-c"]

# Caps cargo's parallel jobs when set.
ARG CARGO_BUILD_JOBS

# midir reads and writes the surfaces' USB-MIDI ports through ALSA.
RUN apt-get update \
 && apt-get install -y --no-install-recommends libasound2-dev pkg-config \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /src/bridge
COPY LICENSE /src/LICENSE
COPY bridge ./
RUN --mount=type=cache,id=bridge-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=bridge-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=bridge-target,target=/src/bridge/target \
    cargo build --release --locked --bin faderz-bridge \
      ${CARGO_BUILD_JOBS:+--jobs "$CARGO_BUILD_JOBS"} \
 && install -Dm0755 target/release/faderz-bridge /out/usr/local/bin/faderz-bridge
COPY --from=about /opt/cargo-about /opt/cargo-about
RUN --mount=type=cache,id=bridge-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=bridge-git,target=/usr/local/cargo/git \
    install -Dm0644 /src/LICENSE /out/usr/share/licenses/faderz-bridge/LICENSE \
 && /opt/cargo-about/bin/cargo-about generate --locked --fail \
      -o /out/usr/share/licenses/faderz-bridge/THIRD-PARTY.txt about.hbs

# The binary, its licence and the licences of what is built into it,
# attached to a release.
FROM scratch AS dist
COPY --from=build /out/usr/local/bin/faderz-bridge \
     /out/usr/share/licenses/faderz-bridge/LICENSE \
     /out/usr/share/licenses/faderz-bridge/THIRD-PARTY.txt /

FROM debian:trixie-20261123-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0

SHELL ["/bin/bash", "-euo", "pipefail", "-c"]

# faderz is reached over wss, verified against the system's CA
# certificates; libasound2 opens the surfaces' MIDI ports.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates libasound2 \
 && rm -rf /var/lib/apt/lists/*

COPY --from=build /out/ /

USER 65532:65532
ENTRYPOINT ["/usr/local/bin/faderz-bridge"]
