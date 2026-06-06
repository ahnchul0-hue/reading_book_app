// 봉투 API 클라이언트. 모든 호출은 단일 게이트웨이 POST /q (+ 업로드 /u) 로 나간다.

import { API_BASE_URL } from './config';
import { open, seal } from './envelope';
import { ApiError, AuthResult, Book, BookText } from './types';

type RespEnvelope = {
  ok: boolean;
  data?: unknown;
  error?: string;
};

async function call<T>(op: string, data: unknown, token?: string): Promise<T> {
  const body = seal({ op, token: token ?? null, data: data ?? null });
  let res: Response;
  try {
    res = await fetch(`${API_BASE_URL}/q`, {
      method: 'POST',
      headers: { 'Content-Type': 'text/plain' },
      body,
    });
  } catch {
    throw new ApiError('E_NETWORK');
  }
  const text = await res.text();
  const env = open<RespEnvelope>(text);
  if (!env.ok) throw new ApiError(env.error ?? 'E_INTERNAL');
  return env.data as T;
}

// ---- 인증 ----
export function signup(id: string, password: string): Promise<AuthResult> {
  return call<AuthResult>('s', { id, password });
}
export function login(id: string, password: string): Promise<AuthResult> {
  return call<AuthResult>('l', { id, password });
}

// ---- 책 ----
export function listBooks(token: string): Promise<{ books: Book[] }> {
  return call<{ books: Book[] }>('bl', null, token);
}
export function getBook(token: string, id: string): Promise<Book> {
  return call<Book>('bg', { id }, token);
}
export function getBookText(token: string, id: string): Promise<BookText> {
  return call<BookText>('bt', { id }, token);
}
export function saveRange(
  token: string,
  id: string,
  range: Record<string, unknown>,
): Promise<{ saved: boolean }> {
  return call<{ saved: boolean }>('br', { id, ...range }, token);
}
export function deleteBook(token: string, id: string): Promise<{ deleted: boolean }> {
  return call<{ deleted: boolean }>('bd', { id }, token);
}

// ---- 업로드 (/u, multipart) ----
export async function uploadBook(
  token: string,
  file: { uri: string; name: string; mimeType?: string },
  title: string,
): Promise<Book> {
  const meta = seal({ op: 'bc', token, data: { title } });
  const form = new FormData();
  form.append('b', meta);
  // React Native FormData 파일 형식
  form.append('f', {
    uri: file.uri,
    name: file.name,
    type: file.mimeType ?? 'application/pdf',
  } as unknown as Blob);

  let res: Response;
  try {
    res = await fetch(`${API_BASE_URL}/u`, { method: 'POST', body: form });
  } catch {
    throw new ApiError('E_NETWORK');
  }
  const text = await res.text();
  const env = open<RespEnvelope>(text);
  if (!env.ok) throw new ApiError(env.error ?? 'E_INTERNAL');
  return env.data as Book;
}
