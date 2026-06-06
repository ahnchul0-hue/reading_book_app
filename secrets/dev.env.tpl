# 1Password dev-secrets vault 참조 — `op run --env-file=secrets/dev.env.tpl -- <cmd>` 로 주입
# 값은 git에 포함되지 않음 (참조만 커밋)
JWT_SECRET=op://dev-secrets/reading_book_app/jwt_secret
DATABASE_URL=op://dev-secrets/reading_book_app/database_url
API_ENVELOPE_KEY=op://dev-secrets/reading_book_app/api_envelope_key
APP_BIND=0.0.0.0:8100
RUST_LOG=info,reading_book_server=debug
