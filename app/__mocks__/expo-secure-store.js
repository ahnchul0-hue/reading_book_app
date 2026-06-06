// 테스트용 expo-secure-store: in-memory Map.
const store = new Map();

module.exports = {
  __esModule: true,
  setItemAsync: async (key, value) => {
    store.set(key, value);
  },
  getItemAsync: async (key) => (store.has(key) ? store.get(key) : null),
  deleteItemAsync: async (key) => {
    store.delete(key);
  },
  __reset: () => store.clear(),
};
