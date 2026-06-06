# reading_book_app

iPhone **Expo Go**에서 동작하는 책 낭독(TTS) 앱. PDF(텍스트 레이어 보유) 또는 붙여넣은 텍스트를 온디바이스 TTS로 읽어준다. 본문 주변 노이즈(제목·챕터·페이지번호)는 자동 감지 + **손 드래그로 읽을 범위 조절**해 제외한다.

## 구조 (모노레포)

| 경로 | 내용 |
|---|---|
| `app/` | Expo (React Native + TypeScript, expo-router) |
| `server/` | Rust 백엔드 (axum, 포트 **8100**) |
| `secrets/` | 1Password `op://` 참조 템플릿 (값 미포함) |
| `justfile` | 빌드·실행·린트 자동화 |

## 핵심 설계

- **TTS**: 온디바이스(`expo-speech`, iOS 내장 음성). 외부 클라우드 미사용.
- **OCR**: 엔진 없음. 업로드 PDF의 **텍스트 레이어 유무만 검사**. 없으면 등록 거부 + 에러 팝업.
- **노이즈 제거**: 반복 머리말/꼬리말·페이지번호 자동 감지 + 리더에서 드래그 범위 조절.
- **API 난독화**: 단일 게이트웨이 `POST /q` + **AEAD 암호화 봉투**(chacha20poly1305 → base64url). ※ 보안이 아닌 난독화. 실기밀성은 HTTPS, 인증은 JWT+argon2.
- **시크릿**: 1Password `dev-secrets` vault, `op run`으로 주입.

## 개발 실행

```bash
# 사전: just, op(1Password CLI 로그인), node, cargo
just be-run        # 백엔드 (op run으로 시크릿 주입, 0.0.0.0:8100)
just fe-install    # 앱 의존성 설치 (최초 1회)
just fe-start      # Expo 시작 → iPhone Expo Go로 QR 스캔
```

> 실기기 접속: iPhone과 Mac이 같은 Wi-Fi여야 하며 `app/lib/config.ts`의 `API_BASE_URL`을 Mac LAN IP로 설정(`http://192.168.x.x:8100`). 또는 `expo start --tunnel`.

### 목업 계정
- ID `ahnchul0` / PW `ahnchul1` (서버 기동 시 자동 시드)

## 린트/포맷
```bash
just fmt    # cargo fmt + prettier
just lint   # cargo fmt --check + clippy + eslint + tsc
```
