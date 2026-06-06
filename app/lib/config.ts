import Constants from 'expo-constants';

type Extra = {
  apiBaseUrl?: string;
  apiEnvelopeKey?: string;
};

const extra = (Constants.expoConfig?.extra ?? {}) as Extra;

/** 백엔드 베이스 URL. 실기기에선 app.config.ts/EXPO_PUBLIC_API_BASE_URL 로 Mac LAN IP 지정. */
export const API_BASE_URL = extra.apiBaseUrl ?? 'http://127.0.0.1:8100';

/** 봉투 대칭키(hex 64자). op run 으로 주입된 API_ENVELOPE_KEY. */
export const API_ENVELOPE_KEY_HEX = extra.apiEnvelopeKey ?? '';

export const hasEnvelopeKey = API_ENVELOPE_KEY_HEX.length === 64;
