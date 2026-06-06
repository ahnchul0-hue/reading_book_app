// Expo flat config + prettier 비충돌
const expoConfig = require('eslint-config-expo/flat');
const prettier = require('eslint-config-prettier');

module.exports = [
  ...expoConfig,
  prettier,
  {
    ignores: ['dist/*', '.expo/*', 'node_modules/*'],
  },
];
