// 테스트용 expo-speech: speak 콜백을 마이크로태스크로 호출해 순차 재생을 시뮬레이션.
//   __setMode('auto')  → onDone 자동 호출(기본)
//   __setMode('error') → onError 호출
//   __setMode('manual')→ 콜백 호출 안 함(테스트가 직접 제어)
const calls = [];
let mode = 'auto';

function speak(text, options = {}) {
  calls.push({ text, options });
  if (mode === 'auto') {
    queueMicrotask(() => options.onDone && options.onDone());
  } else if (mode === 'error') {
    queueMicrotask(() => options.onError && options.onError(new Error('tts fail')));
  }
}

function stop() {
  return Promise.resolve();
}

function getAvailableVoicesAsync() {
  return Promise.resolve([
    { identifier: 'ko-KR-1', name: 'Korean', language: 'ko-KR', quality: 'Default' },
  ]);
}

module.exports = {
  __esModule: true,
  speak,
  stop,
  getAvailableVoicesAsync,
  // 테스트 제어용 헬퍼
  __calls: calls,
  __setMode: (m) => {
    mode = m;
  },
  __reset: () => {
    calls.length = 0;
    mode = 'auto';
  },
};
