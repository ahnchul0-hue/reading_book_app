// 테스트용 expo-crypto: 결정적 난수(재현성). 카운터로 매 호출 다른 바이트열 생성.
let counter = 0;

function getRandomBytes(n) {
  const out = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    out[i] = (i * 31 + counter * 17 + 7) & 0xff;
  }
  counter = (counter + 1) & 0xffff;
  return out;
}

module.exports = {
  __esModule: true,
  getRandomBytes,
  // 일부 코드가 비동기 버전을 쓸 수 있으므로 함께 제공
  getRandomBytesAsync: async (n) => getRandomBytes(n),
};
