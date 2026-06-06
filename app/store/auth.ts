// 인증 상태 (zustand). 토큰/유저ID 보관 + secure-store 동기화.

import { create } from 'zustand';

import { clearSession, loadSession, saveSession } from '@/lib/storage';

type AuthState = {
  token: string | null;
  userId: string | null;
  hydrated: boolean;
  hydrate: () => Promise<void>;
  setAuth: (token: string, userId: string) => Promise<void>;
  logout: () => Promise<void>;
};

export const useAuth = create<AuthState>((set) => ({
  token: null,
  userId: null,
  hydrated: false,
  hydrate: async () => {
    const s = await loadSession();
    set({ token: s?.token ?? null, userId: s?.userId ?? null, hydrated: true });
  },
  setAuth: async (token, userId) => {
    await saveSession(token, userId);
    set({ token, userId });
  },
  logout: async () => {
    await clearSession();
    set({ token: null, userId: null });
  },
}));
