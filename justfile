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

# 단위/통합 테스트는 in-memory DB·더미 키 사용 → 시크릿(op) 불필요.
be-test-unit:
    cargo test --manifest-path server/Cargo.toml

# 커버리지(Homebrew llvm-tools 경로 주입; rustup 없는 환경 대응).
be-cov:
    LLVM_COV=/opt/homebrew/opt/llvm/bin/llvm-cov LLVM_PROFDATA=/opt/homebrew/opt/llvm/bin/llvm-profdata cargo llvm-cov --manifest-path server/Cargo.toml --summary-only

# ---------- 프론트엔드 (Expo) ----------
fe-install:
    cd app && npm install

# Expo 시작 — 봉투 키를 1Password로 주입. 실기기는 EXPO_PUBLIC_API_BASE_URL 에 Mac LAN IP 지정.
fe-start:
    op run --env-file={{envfile}} -- sh -c 'cd app && npx expo start'

# 터널 모드(같은 Wi-Fi 가 아닐 때)
fe-start-tunnel:
    op run --env-file={{envfile}} -- sh -c 'cd app && npx expo start --tunnel'

# iPhone(Expo Go) 실행 — Mac LAN IP 자동 주입(폰과 같은 Wi-Fi 필요).
fe-phone:
    #!/usr/bin/env bash
    set -euo pipefail
    ip=$(ipconfig getifaddr en0 || ipconfig getifaddr en1)
    echo "📡 백엔드 LAN 주소: http://$ip:8100  (앱이 이 주소로 접속)"
    EXPO_PUBLIC_API_BASE_URL="http://$ip:8100" \
      op run --env-file={{envfile}} -- sh -c 'cd app && npx expo start'

fe-lint:
    cd app && npm run lint

fe-format:
    cd app && npm run format

fe-typecheck:
    cd app && npx tsc --noEmit

# 프론트엔드 테스트 + 커버리지(jest-expo).
fe-test:
    cd app && npm test -- --coverage

# ---------- 통합 ----------
fmt: be-fmt fe-format
lint: be-fmt-check be-lint fe-lint fe-typecheck
build: be-build fe-typecheck
# 전체 테스트(프론트 jest + 백엔드 cargo). 시크릿 불필요.
test: fe-test be-test-unit
