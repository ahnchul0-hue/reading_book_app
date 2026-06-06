import * as Speech from 'expo-speech';

import { getAvailableVoices, splitSentences, TtsPlayer } from '@/lib/tts';

const speechMock = Speech as unknown as {
  __calls: { text: string; options: Record<string, unknown> }[];
  __setMode: (m: 'auto' | 'error' | 'manual') => void;
  __reset: () => void;
};

const tick = () => new Promise<void>((r) => setTimeout(r, 0));
async function drain(p: TtsPlayer) {
  for (let i = 0; i < 50 && p.isPlaying; i++) await tick();
}

beforeEach(() => speechMock.__reset());

describe('splitSentences', () => {
  it('종결부호/공백 기준 분할 + trim + 빈청크 제거', () => {
    expect(splitSentences('안녕하세요. 반갑습니다! 잘 가요?')).toEqual([
      '안녕하세요.',
      '반갑습니다!',
      '잘 가요?',
    ]);
  });

  it('한글 종결부호(。…)와 연속 줄바꿈 처리', () => {
    expect(splitSentences('첫줄。\n둘째줄…\n\n셋째줄')).toEqual(['첫줄。', '둘째줄…', '셋째줄']);
  });

  it('종결부호 없는 단일 문장', () => {
    expect(splitSentences('종결부호 없음')).toEqual(['종결부호 없음']);
  });

  it('빈 문자열/공백 → []', () => {
    expect(splitSentences('   ')).toEqual([]);
    expect(splitSentences('')).toEqual([]);
  });
});

describe('TtsPlayer', () => {
  it('청크를 순차 재생 후 onDone', async () => {
    const idx: number[] = [];
    let done = false;
    const p = new TtsPlayer(
      {},
      {
        onIndex: (i) => idx.push(i),
        onDone: () => {
          done = true;
        },
      },
    );
    p.setChunks(['a', 'b', 'c']);
    p.start();
    await drain(p);
    expect(idx).toEqual([0, 1, 2]);
    expect(done).toBe(true);
    expect(p.isPlaying).toBe(false);
  });

  it('start(from) 인덱스 클램프 (음수→0, 초과→즉시 종료)', async () => {
    const idx: number[] = [];
    const p = new TtsPlayer({}, { onIndex: (i) => idx.push(i) });
    p.setChunks(['a', 'b', 'c']);
    p.start(-5);
    await drain(p);
    expect(idx[0]).toBe(0);

    let done = false;
    const p2 = new TtsPlayer(
      {},
      {
        onDone: () => {
          done = true;
        },
      },
    );
    p2.setChunks(['a', 'b']);
    p2.start(99);
    for (let i = 0; i < 5; i++) await tick();
    expect(done).toBe(true);
  });

  it('pause 는 진행 중단 + 인덱스 유지', () => {
    speechMock.__setMode('manual');
    const p = new TtsPlayer();
    p.setChunks(['a', 'b', 'c']);
    p.start();
    expect(p.isPlaying).toBe(true);
    p.pause();
    expect(p.isPlaying).toBe(false);
    expect(p.currentIndex).toBe(0);
  });

  it('stop 은 인덱스 0 으로 리셋', () => {
    speechMock.__setMode('manual');
    const p = new TtsPlayer();
    p.setChunks(['a', 'b']);
    p.start(1);
    expect(p.currentIndex).toBe(1);
    p.stop();
    expect(p.isPlaying).toBe(false);
    expect(p.currentIndex).toBe(0);
  });

  it('onError 시 재생 중단', async () => {
    speechMock.__setMode('error');
    let err: unknown = null;
    const p = new TtsPlayer(
      {},
      {
        onError: (e) => {
          err = e;
        },
      },
    );
    p.setChunks(['a']);
    p.start();
    for (let i = 0; i < 5; i++) await tick();
    expect(err).toBeInstanceOf(Error);
    expect(p.isPlaying).toBe(false);
  });

  it('setOptions 머지 후 speak 에 전달', async () => {
    const p = new TtsPlayer({ rate: 1.0 });
    p.setOptions({ rate: 1.5, voice: 'v1' });
    p.setChunks(['x']);
    p.start();
    await drain(p);
    expect(speechMock.__calls[0].options.rate).toBe(1.5);
    expect(speechMock.__calls[0].options.voice).toBe('v1');
    expect(speechMock.__calls[0].options.language).toBe('ko-KR');
  });
});

describe('getAvailableVoices', () => {
  it('보이스 목록 반환', async () => {
    const voices = await getAvailableVoices();
    expect(voices.length).toBeGreaterThan(0);
  });
});
