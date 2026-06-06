import { open, seal } from '@/lib/envelope';

describe('envelope seal/open', () => {
  it('객체 라운드트립 (한글/중첩/배열/숫자/불리언)', () => {
    const payload = { op: 's', token: null, data: { id: '한글아이디', n: 42, b: true, arr: [1, 2, 3] } };
    const wire = seal(payload);
    expect(open(wire)).toEqual(payload);
  });

  it('출력은 base64url 알파벳만 포함', () => {
    const wire = seal({ x: 1 });
    expect(wire).toMatch(/^[A-Za-z0-9_-]+$/);
  });

  it('빈 객체/빈 문자열 라운드트립', () => {
    expect(open(seal({}))).toEqual({});
    expect(open<{ s: string }>(seal({ s: '' }))).toEqual({ s: '' });
  });

  it('큰 페이로드 라운드트립 (base64 경계 포함)', () => {
    const big = { text: 'あ'.repeat(5000), list: Array.from({ length: 200 }, (_, i) => i) };
    expect(open(seal(big))).toEqual(big);
  });

  it('변조된 봉투는 throw (AEAD 검증 실패)', () => {
    const wire = seal({ secret: 'value' });
    const mid = Math.floor(wire.length / 2);
    const flipped = wire.slice(0, mid) + (wire[mid] === 'A' ? 'B' : 'A') + wire.slice(mid + 1);
    expect(() => open(flipped)).toThrow();
  });

  it('봉투 키 미설정/형식오류 시 throw', () => {
    jest.isolateModules(() => {
      jest.doMock('expo-constants', () => ({
        __esModule: true,
        default: { expoConfig: { extra: {} } },
      }));
      // eslint-disable-next-line @typescript-eslint/no-require-imports
      const env = require('@/lib/envelope');
      expect(() => env.seal({ a: 1 })).toThrow(/API_ENVELOPE_KEY/);
    });
  });
});
