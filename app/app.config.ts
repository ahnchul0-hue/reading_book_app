import { ConfigContext, ExpoConfig } from 'expo/config';

// app.json 정적 설정에 동적 extra(시크릿/엔드포인트)를 주입한다.
// API_ENVELOPE_KEY 는 1Password op run 으로 주입되며 git 에 포함되지 않는다.
//   op run --env-file=secrets/dev.env.tpl -- npx expo start
export default ({ config }: ConfigContext): ExpoConfig => ({
  ...config,
  name: config.name ?? 'reading-book-app',
  slug: config.slug ?? 'reading-book-app',
  extra: {
    ...config.extra,
    // Mac LAN IP 로 바꾸면 실기기(Expo Go)에서 접속 가능. 예: http://192.168.0.10:8100
    apiBaseUrl: process.env.EXPO_PUBLIC_API_BASE_URL ?? 'http://127.0.0.1:8100',
    // chacha20poly1305 32바이트 키(hex 64자). 백엔드 API_ENVELOPE_KEY 와 동일해야 함.
    apiEnvelopeKey: process.env.API_ENVELOPE_KEY ?? '',
  },
});
