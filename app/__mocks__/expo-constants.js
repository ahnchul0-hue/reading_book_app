// 테스트용 expo-constants: 봉투 키(hex 64자) + 베이스 URL 주입.
module.exports = {
  __esModule: true,
  default: {
    expoConfig: {
      extra: {
        apiBaseUrl: 'http://test.local:8100',
        // 32바이트(hex 64자) 더미 키
        apiEnvelopeKey: 'ab'.repeat(32),
      },
    },
  },
};
