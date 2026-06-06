import { Link, useRouter } from 'expo-router';
import { useEffect, useState } from 'react';
import {
  ActivityIndicator,
  Alert,
  KeyboardAvoidingView,
  Platform,
  Pressable,
  StyleSheet,
  Switch,
  Text,
  TextInput,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { login } from '@/lib/api';
import { loadCredentials, saveCredentials, clearCredentials } from '@/lib/storage';
import { ApiError } from '@/lib/types';
import { useAuth } from '@/store/auth';

const PRIMARY = '#1565C0';

export default function LoginScreen() {
  const router = useRouter();
  const insets = useSafeAreaInsets();
  const setAuth = useAuth((s) => s.setAuth);

  const [id, setId] = useState('');
  const [password, setPassword] = useState('');
  const [remember, setRemember] = useState(false);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    void (async () => {
      const saved = await loadCredentials();
      if (saved) {
        setId(saved.id);
        setPassword(saved.password);
        setRemember(true);
      }
    })();
  }, []);

  const onLogin = async () => {
    if (!id.trim() || !password) {
      Alert.alert('입력 확인', '아이디와 비밀번호를 모두 입력하세요.');
      return;
    }
    setLoading(true);
    try {
      const res = await login(id.trim(), password);
      await setAuth(res.token, res.id);
      if (remember) {
        await saveCredentials(id.trim(), password);
      } else {
        await clearCredentials();
      }
      router.replace('/(app)/library');
    } catch (e) {
      const code = e instanceof ApiError ? e.code : '';
      if (code === 'E_UNAUTHORIZED') {
        Alert.alert('로그인 실패', '아이디 또는 비밀번호가 올바르지 않습니다.');
      } else if (code === 'E_NETWORK') {
        Alert.alert(
          '연결 실패',
          '서버에 연결할 수 없습니다. 백엔드와 같은 네트워크인지 확인하세요.',
        );
      } else {
        Alert.alert('오류', '로그인 중 오류가 발생했습니다.');
      }
    } finally {
      setLoading(false);
    }
  };

  return (
    <KeyboardAvoidingView
      style={[styles.container, { paddingTop: insets.top }]}
      behavior={Platform.OS === 'ios' ? 'padding' : undefined}
    >
      <View style={styles.card}>
        <Text style={styles.title}>책 읽어주기</Text>
        <Text style={styles.subtitle}>PDF·텍스트를 음성으로</Text>

        <TextInput
          style={styles.input}
          placeholder="아이디"
          autoCapitalize="none"
          autoCorrect={false}
          value={id}
          onChangeText={setId}
        />
        <TextInput
          style={styles.input}
          placeholder="비밀번호"
          secureTextEntry
          value={password}
          onChangeText={setPassword}
        />

        <View style={styles.rememberRow}>
          <Text style={styles.rememberText}>로그인 저장</Text>
          <Switch value={remember} onValueChange={setRemember} />
        </View>

        <Pressable
          style={[styles.button, loading && styles.buttonDisabled]}
          onPress={onLogin}
          disabled={loading}
        >
          {loading ? (
            <ActivityIndicator color="#fff" />
          ) : (
            <Text style={styles.buttonText}>로그인</Text>
          )}
        </Pressable>

        <View style={styles.footer}>
          <Text style={styles.footerText}>계정이 없으신가요? </Text>
          <Link href="/(auth)/signup" style={styles.link}>
            회원가입
          </Link>
        </View>

        <Text style={styles.mock}>목업: ahnchul0 / ahnchul1</Text>
      </View>
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: '#F5F6F8', justifyContent: 'center', padding: 24 },
  card: {
    backgroundColor: '#fff',
    borderRadius: 16,
    padding: 24,
    shadowColor: '#000',
    shadowOpacity: 0.06,
    shadowRadius: 12,
    shadowOffset: { width: 0, height: 4 },
    elevation: 2,
  },
  title: { fontSize: 26, fontWeight: '800', color: PRIMARY, textAlign: 'center' },
  subtitle: { fontSize: 13, color: '#78909C', textAlign: 'center', marginTop: 4, marginBottom: 24 },
  input: {
    borderWidth: 1,
    borderColor: '#E0E0E0',
    borderRadius: 8,
    paddingHorizontal: 14,
    paddingVertical: 12,
    fontSize: 15,
    marginBottom: 12,
    backgroundColor: '#FAFAFA',
  },
  rememberRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    marginBottom: 16,
  },
  rememberText: { fontSize: 14, color: '#455A64' },
  button: {
    backgroundColor: PRIMARY,
    borderRadius: 8,
    paddingVertical: 14,
    alignItems: 'center',
  },
  buttonDisabled: { opacity: 0.6 },
  buttonText: { color: '#fff', fontSize: 16, fontWeight: '700' },
  footer: { flexDirection: 'row', justifyContent: 'center', marginTop: 18 },
  footerText: { color: '#78909C', fontSize: 14 },
  link: { color: PRIMARY, fontSize: 14, fontWeight: '700' },
  mock: { textAlign: 'center', color: '#B0BEC5', fontSize: 12, marginTop: 16 },
});
