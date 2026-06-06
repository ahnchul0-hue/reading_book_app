import * as SecureStore from 'expo-secure-store';

import { useAuth } from '@/store/auth';

beforeEach(() => {
  (SecureStore as unknown as { __reset: () => void }).__reset();
  useAuth.setState({ token: null, userId: null, hydrated: false });
});

describe('useAuth store', () => {
  it('setAuth: 상태 반영 + 세션 영속화', async () => {
    await useAuth.getState().setAuth('tok', 'u1');
    expect(useAuth.getState().token).toBe('tok');
    expect(useAuth.getState().userId).toBe('u1');
    expect(await SecureStore.getItemAsync('rb_token')).toBe('tok');
  });

  it('hydrate: 저장된 세션 복원 + hydrated=true', async () => {
    await SecureStore.setItemAsync('rb_token', 'tk');
    await SecureStore.setItemAsync('rb_user', 'uu');
    await useAuth.getState().hydrate();
    const s = useAuth.getState();
    expect(s.token).toBe('tk');
    expect(s.userId).toBe('uu');
    expect(s.hydrated).toBe(true);
  });

  it('hydrate: 세션 없으면 빈 상태 + hydrated=true', async () => {
    await useAuth.getState().hydrate();
    const s = useAuth.getState();
    expect(s.token).toBeNull();
    expect(s.userId).toBeNull();
    expect(s.hydrated).toBe(true);
  });

  it('logout: 상태 초기화 + 세션 삭제', async () => {
    await useAuth.getState().setAuth('tok', 'u1');
    await useAuth.getState().logout();
    expect(useAuth.getState().token).toBeNull();
    expect(useAuth.getState().userId).toBeNull();
    expect(await SecureStore.getItemAsync('rb_token')).toBeNull();
  });
});
