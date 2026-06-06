import * as SecureStore from 'expo-secure-store';

import {
  clearCredentials,
  clearSession,
  loadCredentials,
  loadSession,
  saveCredentials,
  saveSession,
} from '@/lib/storage';

beforeEach(() => (SecureStore as unknown as { __reset: () => void }).__reset());

describe('session storage', () => {
  it('세션 저장/로드 라운드트립', async () => {
    await saveSession('tok', 'user1');
    expect(await loadSession()).toEqual({ token: 'tok', userId: 'user1' });
  });

  it('clear 후 null', async () => {
    await saveSession('tok', 'user1');
    await clearSession();
    expect(await loadSession()).toBeNull();
  });

  it('저장 없으면 null', async () => {
    expect(await loadSession()).toBeNull();
  });

  it('부분 누락(토큰만) → null', async () => {
    await SecureStore.setItemAsync('rb_token', 'only-token');
    expect(await loadSession()).toBeNull();
  });
});

describe('credentials storage', () => {
  it('자격증명 저장/로드 라운드트립', async () => {
    await saveCredentials('id1', 'pw1');
    expect(await loadCredentials()).toEqual({ id: 'id1', password: 'pw1' });
  });

  it('clear 후 null', async () => {
    await saveCredentials('id1', 'pw1');
    await clearCredentials();
    expect(await loadCredentials()).toBeNull();
  });

  it('저장 없으면 null', async () => {
    expect(await loadCredentials()).toBeNull();
  });
});
