// [에이전트 D 구현 보강] 재생 상태 (zustand): 현재 인덱스, 재생여부, 속도/음성.
import { create } from 'zustand';

type PlayerState = {
  playing: boolean;
  index: number;
  rate: number;
  voice: string | null;
  setPlaying: (v: boolean) => void;
  setIndex: (i: number) => void;
  setRate: (r: number) => void;
  setVoice: (v: string | null) => void;
};

export const usePlayer = create<PlayerState>((set) => ({
  playing: false,
  index: 0,
  rate: 1.0,
  voice: null,
  setPlaying: (playing) => set({ playing }),
  setIndex: (index) => set({ index }),
  setRate: (rate) => set({ rate }),
  setVoice: (voice) => set({ voice }),
}));
