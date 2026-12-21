FROM rust:1-bookworm AS build
WORKDIR /build
COPY . .
RUN cargo test --locked && cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /build/target/release/sportzoo /usr/local/bin/sportzoo
COPY assets ./assets
USER 10001
ENV BIND=0.0.0.0:8080
EXPOSE 8080
CMD ["sportzoo"]
