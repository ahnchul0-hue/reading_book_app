import * as api from '@/lib/api';
import { open, seal } from '@/lib/envelope';

import { mockBook } from './fixtures';

type Init = { method?: string; body?: unknown; headers?: unknown };

function setFetch(impl: (url: string, init: Init) => Promise<unknown>) {
  (global as unknown as { fetch: unknown }).fetch = jest.fn(impl);
}

afterEach(() => jest.restoreAllMocks());

describe('api client (/q)', () => {
  it('login: 유효 봉투 전송 + data 추출', async () => {
    let captured: { url: string; body: unknown } | undefined;
    setFetch(async (url, init) => {
      captured = { url, body: init.body };
      return { text: async () => seal({ ok: true, data: { id: 'u', token: 'tok' } }) };
    });
    const res = await api.login('u', 'pw');
    expect(res).toEqual({ id: 'u', token: 'tok' });
    expect(captured!.url).toContain('/q');
    const sent = open<{ op: string; token: unknown; data: unknown }>(captured!.body as string);
    expect(sent.op).toBe('l');
    expect(sent.data).toEqual({ id: 'u', password: 'pw' });
    expect(sent.token).toBeNull();
  });

  it('signup: op = s', async () => {
    let sent: { op: string } | undefined;
    setFetch(async (_u, init) => {
      sent = open(init.body as string);
      return { text: async () => seal({ ok: true, data: { id: 'x', token: 't' } }) };
    });
    await api.signup('x', 'pw');
    expect(sent!.op).toBe('s');
  });

  it('listBooks: 토큰 전달 + books 반환', async () => {
    let sent: { op: string; token: unknown } | undefined;
    setFetch(async (_u, init) => {
      sent = open(init.body as string);
      return { text: async () => seal({ ok: true, data: { books: [mockBook] } }) };
    });
    const res = await api.listBooks('mytoken');
    expect(res.books[0].id).toBe(mockBook.id);
    expect(sent!.op).toBe('bl');
    expect(sent!.token).toBe('mytoken');
  });

  it('saveRange: id + range 병합 → op br', async () => {
    let sent: { op: string; data: unknown } | undefined;
    setFetch(async (_u, init) => {
      sent = open(init.body as string);
      return { text: async () => seal({ ok: true, data: { saved: true } }) };
    });
    const res = await api.saveRange('tok', 'book-1', { rate: 1.5, startPage: 2 });
    expect(res.saved).toBe(true);
    expect(sent!.op).toBe('br');
    expect(sent!.data).toEqual({ id: 'book-1', rate: 1.5, startPage: 2 });
  });

  it('getBook/getBookText/deleteBook → bg/bt/bd', async () => {
    const ops: string[] = [];
    setFetch(async (_u, init) => {
      ops.push(open<{ op: string }>(init.body as string).op);
      return { text: async () => seal({ ok: true, data: {} }) };
    });
    await api.getBook('t', 'b');
    await api.getBookText('t', 'b');
    await api.deleteBook('t', 'b');
    expect(ops).toEqual(['bg', 'bt', 'bd']);
  });

  it('ok:false → ApiError(error 코드)', async () => {
    setFetch(async () => ({ text: async () => seal({ ok: false, error: 'E_UNAUTHORIZED' }) }));
    await expect(api.login('u', 'bad')).rejects.toMatchObject({ code: 'E_UNAUTHORIZED' });
  });

  it('error 누락 → E_INTERNAL', async () => {
    setFetch(async () => ({ text: async () => seal({ ok: false }) }));
    await expect(api.login('u', 'x')).rejects.toMatchObject({ code: 'E_INTERNAL' });
  });

  it('fetch 실패 → E_NETWORK', async () => {
    setFetch(async () => {
      throw new Error('down');
    });
    await expect(api.listBooks('t')).rejects.toMatchObject({ code: 'E_NETWORK' });
  });
});

describe('uploadBook (/u)', () => {
  it('multipart 구성 + 성공 시 book 반환', async () => {
    let captured: { url: string; init: Init } | undefined;
    setFetch(async (url, init) => {
      captured = { url, init };
      return { text: async () => seal({ ok: true, data: mockBook }) };
    });
    const res = await api.uploadBook('tok', { uri: 'file:///x.pdf', name: 'x.pdf' }, '제목');
    expect(res.id).toBe(mockBook.id);
    expect(captured!.url).toContain('/u');
    expect(captured!.init.method).toBe('POST');
    expect(captured!.init.body).toBeInstanceOf(FormData);
  });

  it('fetch 실패 → E_NETWORK', async () => {
    setFetch(async () => {
      throw new Error('x');
    });
    await expect(
      api.uploadBook('t', { uri: 'u', name: 'n' }, 't'),
    ).rejects.toMatchObject({ code: 'E_NETWORK' });
  });

  it('ok:false → ApiError', async () => {
    setFetch(async () => ({ text: async () => seal({ ok: false, error: 'E_NO_TEXT_LAYER' }) }));
    await expect(
      api.uploadBook('t', { uri: 'u', name: 'n' }, 't'),
    ).rejects.toMatchObject({ code: 'E_NO_TEXT_LAYER' });
  });
});
