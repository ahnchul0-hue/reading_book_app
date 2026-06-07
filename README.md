# reading_book_app

![CI](https://github.com/ahnchul0-hue/reading_book_app/actions/workflows/ci.yml/badge.svg)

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
just fe-start      # Expo 시작 (시뮬레이터/로컬용, 127.0.0.1:8100)
```

## 📱 iPhone에서 Expo Go로 실행하기

앱은 순수 Expo 모듈만 쓰므로 **빌드 없이 Expo Go에서 바로** 구동된다. 백엔드는 Mac에서 돌리고 iPhone이 같은 Wi-Fi의 LAN으로 접속한다.

1. **iPhone에 Expo Go 설치** — App Store에서 "Expo Go"(최신 버전). 앱은 **Expo SDK 54**(Expo Go iOS 2.25.x가 지원하는 최신)에 맞춰져 있다. "incompatible/newer Expo Go" 에러가 나면 Expo Go를 업데이트할 것.
2. **iPhone과 Mac을 같은 Wi-Fi에 연결.**
3. **백엔드 실행**(터미널 1):
   ```bash
   just be-run
   ```
   최초 1회 macOS 방화벽 "수신 연결 허용" 팝업이 뜨면 **허용**(LAN 노출 필요).
4. **앱 dev 서버 실행**(터미널 2):
   ```bash
   just fe-phone     # Mac LAN IP를 EXPO_PUBLIC_API_BASE_URL로 자동 주입 + 봉투키 주입
   ```
   출력된 `📡 백엔드 LAN 주소`와 터미널 QR 코드를 확인한다.
5. **iPhone 기본 카메라**로 QR 스캔 → Expo Go로 열림. (또는 Expo Go의 *Enter URL manually*에 `exp://<MacLAN_IP>:8081` 입력. Expo 계정 로그인은 불필요)
6. **로그인**: 목업 계정 `ahnchul0` / `ahnchul1` → 서재가 보이면 LAN 접속 + 봉투키 일치가 정상. PDF 업로드·리더·TTS까지 확인.

### 목업 계정
- ID `ahnchul0` / PW `ahnchul1` (서버 기동 시 자동 시드)

### 트러블슈팅
- **서재 로딩 실패** → 폰·Mac이 같은 Wi-Fi인지(게스트망/VPN 주의), 방화벽을 허용했는지, `just fe-phone`이 출력한 IP가 맞는지 확인.
- **`API_ENVELOPE_KEY 미설정` 에러** → `op signin`으로 1Password 로그인 상태인지, `dev-secrets` vault 접근 가능한지 확인.
- **IP를 못 찾음**(`ipconfig getifaddr en0` 빈 값) → IP를 직접 확인 후 수동 실행:
  ```bash
  EXPO_PUBLIC_API_BASE_URL=http://<MacLAN_IP>:8100 just fe-start
  ```
- 같은 Wi-Fi가 아니면 `just fe-start-tunnel`(터널 모드)로 우회 가능(느림).

## CI

`.github/workflows/ci.yml` — `push`(main)/`pull_request`마다 자동 실행:
- **backend**: `cargo fmt --check` → `clippy -D warnings` → `cargo test` (시크릿 불필요, in-memory DB)
- **frontend**: `npm ci` → `lint` → `tsc --noEmit` → `jest --coverage`(라인 90% 게이트 강제)

로컬 선검증: `just lint && just test`

## 린트/포맷
```bash
just fmt    # cargo fmt + prettier
just lint   # cargo fmt --check + clippy + eslint + tsc
```
