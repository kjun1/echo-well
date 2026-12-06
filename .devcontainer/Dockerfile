FROM rust:1.100.0-bookworm
ARG MISE_VERSION=2026.12.3
ARG MISE_SHA256=6bf81f3b5697e84af967aa94ebce9cc848ef5f1975216f19c1f211c6f476a172
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl git python3 && rm -rf /var/lib/apt/lists/* \
    && rustup component add rustfmt clippy \
    && curl -fsSL --retry 3 "https://github.com/jdx/mise/releases/download/v${MISE_VERSION}/mise-v${MISE_VERSION}-linux-x64.tar.gz" -o /tmp/mise.tgz \
    && echo "${MISE_SHA256}  /tmp/mise.tgz" | sha256sum -c - \
    && tar -xzf /tmp/mise.tgz -C /tmp mise/bin/mise && install /tmp/mise/bin/mise /usr/local/bin/mise \
    && rm -r /tmp/mise /tmp/mise.tgz && useradd -m -s /bin/bash maker
USER maker
ENV CARGO_HOME=/home/maker/.cargo
ENV PATH=/home/maker/.local/share/mise/shims:/home/maker/.cargo/bin:${PATH}
