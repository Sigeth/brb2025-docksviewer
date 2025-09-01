FROM rust:1.86.0-slim-bookworm AS builder

RUN apt update && apt install -y ca-certificates curl libssl-dev pkg-config
WORKDIR /app
COPY . .
RUN cargo build --release
RUN mkdir -p /app/target/release/ && touch /app/target/release/docksviewer

FROM debian:bookworm-slim AS runtime

RUN apt update && apt install -y ca-certificates curl libssl-dev

WORKDIR /app
COPY ./templates /app/templates
COPY ./public /app/public
COPY ./boats.json /app/boats.json
COPY --from=builder /app/target/release/docksviewer /app/docksviewer

RUN useradd zerodai
USER zerodai

ENV PORT=80
CMD ["/app/docksviewer"]
