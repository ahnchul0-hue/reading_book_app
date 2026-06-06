# reading_book_app — 작업 자동화
# 시크릿은 1Password op run으로 주입한다.

set dotenv-load := false
envfile := "secrets/dev.env.tpl"

default:
    @just --list

# ---------- 백엔드 (Rust, 포트 8100) ----------
be-run:
    op run --env-file={{envfile}} -- cargo run --manifest-path server/Cargo.toml

be-build:
    cargo build --manifest-path server/Cargo.toml

be-fmt:
    cargo fmt --manifest-path server/Cargo.toml

be-fmt-check:
    cargo fmt --manifest-path server/Cargo.toml -- --check

be-lint:
    cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings

be-test:
    op run --env-file={{envfile}} -- cargo test --manifest-path server/Cargo.toml

# ---------- 프론트엔드 (Expo) ----------
fe-install:
    cd app && npm install

# Expo 시작 — 봉투 키를 1Password로 주입. 실기기는 EXPO_PUBLIC_API_BASE_URL 에 Mac LAN IP 지정.
fe-start:
    op run --env-file={{envfile}} -- sh -c 'cd app && npx expo start'

# 터널 모드(같은 Wi-Fi 가 아닐 때)
fe-start-tunnel:
    op run --env-file={{envfile}} -- sh -c 'cd app && npx expo start --tunnel'

fe-lint:
    cd app && npm run lint

fe-format:
    cd app && npm run format

fe-typecheck:
    cd app && npx tsc --noEmit

# ---------- 통합 ----------
fmt: be-fmt fe-format
lint: be-fmt-check be-lint fe-lint fe-typecheck
build: be-build fe-typecheck
