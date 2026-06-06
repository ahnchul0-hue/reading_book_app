// 온디바이스 TTS 래퍼 (expo-speech). 문장 단위로 순차 재생하며 현재 인덱스를 콜백한다.

import * as Speech from 'expo-speech';

export type TtsOptions = {
  language?: string;
  rate?: number; // 0.1 ~ 2.0 (expo-speech 기준 1.0 보통)
  pitch?: number;
  voice?: string;
};

export type TtsCallbacks = {
  onIndex?: (index: number) => void; // 현재 읽는 청크
  onDone?: () => void;
  onError?: (e: unknown) => void;
};

/** 텍스트를 문장 단위로 분할(한국어/영문 종결부호 + 줄바꿈 기준). */
export function splitSentences(text: string): string[] {
  return text
    .split(/(?<=[.!?。…\n])\s+|\n+/)
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
}

export class TtsPlayer {
  private chunks: string[] = [];
  private idx = 0;
  private playing = false;
  private opts: TtsOptions;
  private cb: TtsCallbacks;

  constructor(opts: TtsOptions = {}, cb: TtsCallbacks = {}) {
    this.opts = opts;
    this.cb = cb;
  }

  setChunks(chunks: string[]) {
    this.chunks = chunks;
    this.idx = 0;
  }

  get currentIndex() {
    return this.idx;
  }
  get isPlaying() {
    return this.playing;
  }

  start(from = 0) {
    this.idx = Math.max(0, Math.min(from, this.chunks.length));
    this.playing = true;
    this.speakCurrent();
  }

  private speakCurrent() {
    if (!this.playing) return;
    if (this.idx >= this.chunks.length) {
      this.playing = false;
      this.cb.onDone?.();
      return;
    }
    this.cb.onIndex?.(this.idx);
    Speech.speak(this.chunks[this.idx], {
      language: this.opts.language ?? 'ko-KR',
      rate: this.opts.rate ?? 1.0,
      pitch: this.opts.pitch ?? 1.0,
      voice: this.opts.voice,
      onDone: () => {
        if (!this.playing) return;
        this.idx += 1;
        this.speakCurrent();
      },
      onError: (e) => {
        this.playing = false;
        this.cb.onError?.(e);
      },
    });
  }

  pause() {
    this.playing = false;
    void Speech.stop();
  }

  stop() {
    this.playing = false;
    this.idx = 0;
    void Speech.stop();
  }

  setOptions(opts: TtsOptions) {
    this.opts = { ...this.opts, ...opts };
  }
}

export function getAvailableVoices() {
  return Speech.getAvailableVoicesAsync();
}
