// Expo 기본 프리셋. (테스트 시 jest-expo/babel-jest 가 이 설정을 읽어 ESM→CJS 변환)
module.exports = function (api) {
  api.cache(true);
  return {
    presets: ['babel-preset-expo'],
  };
};
