// expo-secure-store 래퍼. 로그인 토큰 + (선택)저장된 ID/PW.

import * as SecureStore from 'expo-secure-store';

const K_TOKEN = 'rb_token';
const K_USER = 'rb_user';
const K_SAVED_ID = 'rb_saved_id';
const K_SAVED_PW = 'rb_saved_pw';

export async function saveSession(token: string, userId: string): Promise<void> {
  await SecureStore.setItemAsync(K_TOKEN, token);
  await SecureStore.setItemAsync(K_USER, userId);
}

export async function loadSession(): Promise<{ token: string; userId: string } | null> {
  const token = await SecureStore.getItemAsync(K_TOKEN);
  const userId = await SecureStore.getItemAsync(K_USER);
  if (token && userId) return { token, userId };
  return null;
}

export async function clearSession(): Promise<void> {
  await SecureStore.deleteItemAsync(K_TOKEN);
  await SecureStore.deleteItemAsync(K_USER);
}

/** "로그인 저장" 체크 시 ID/PW 보관 (로그인 화면 자동 채움용). */
export async function saveCredentials(id: string, password: string): Promise<void> {
  await SecureStore.setItemAsync(K_SAVED_ID, id);
  await SecureStore.setItemAsync(K_SAVED_PW, password);
}

export async function loadCredentials(): Promise<{ id: string; password: string } | null> {
  const id = await SecureStore.getItemAsync(K_SAVED_ID);
  const password = await SecureStore.getItemAsync(K_SAVED_PW);
  if (id && password) return { id, password };
  return null;
}

export async function clearCredentials(): Promise<void> {
  await SecureStore.deleteItemAsync(K_SAVED_ID);
  await SecureStore.deleteItemAsync(K_SAVED_PW);
}
