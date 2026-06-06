import { Link, useRouter } from 'expo-router';
import { useState } from 'react';
import {
  ActivityIndicator,
  Alert,
  KeyboardAvoidingView,
  Platform,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { signup } from '@/lib/api';
import { ApiError } from '@/lib/types';
import { useAuth } from '@/store/auth';

const PRIMARY = '#1565C0';

export default function SignupScreen() {
  const router = useRouter();
  const insets = useSafeAreaInsets();
  const setAuth = useAuth((s) => s.setAuth);

  const [id, setId] = useState('');
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [loading, setLoading] = useState(false);

  const onSignup = async () => {
    if (!id.trim() || !password) {
      Alert.alert('입력 확인', '아이디와 비밀번호를 입력하세요.');
      return;
    }
    if (password !== confirm) {
      Alert.alert('입력 확인', '비밀번호가 일치하지 않습니다.');
      return;
    }
    setLoading(true);
    try {
      const res = await signup(id.trim(), password);
      await setAuth(res.token, res.id);
      router.replace('/(app)/library');
    } catch (e) {
      const code = e instanceof ApiError ? e.code : '';
      if (code === 'E_CONFLICT') {
        Alert.alert('가입 실패', '이미 존재하는 아이디입니다.');
      } else if (code === 'E_NETWORK') {
        Alert.alert(
          '연결 실패',
          '서버에 연결할 수 없습니다. 백엔드와 같은 네트워크인지 확인하세요.',
        );
      } else {
        Alert.alert('오류', '회원가입 중 오류가 발생했습니다.');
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
        <Text style={styles.title}>회원가입</Text>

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
        <TextInput
          style={styles.input}
          placeholder="비밀번호 확인"
          secureTextEntry
          value={confirm}
          onChangeText={setConfirm}
        />

        <Pressable
          style={[styles.button, loading && styles.buttonDisabled]}
          onPress={onSignup}
          disabled={loading}
        >
          {loading ? (
            <ActivityIndicator color="#fff" />
          ) : (
            <Text style={styles.buttonText}>가입하기</Text>
          )}
        </Pressable>

        <View style={styles.footer}>
          <Link href="/(auth)/login" style={styles.link}>
            로그인으로 돌아가기
          </Link>
        </View>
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
  title: { fontSize: 24, fontWeight: '800', color: PRIMARY, textAlign: 'center', marginBottom: 20 },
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
  button: {
    backgroundColor: PRIMARY,
    borderRadius: 8,
    paddingVertical: 14,
    alignItems: 'center',
    marginTop: 4,
  },
  buttonDisabled: { opacity: 0.6 },
  buttonText: { color: '#fff', fontSize: 16, fontWeight: '700' },
  footer: { flexDirection: 'row', justifyContent: 'center', marginTop: 18 },
  link: { color: PRIMARY, fontSize: 14, fontWeight: '700' },
});
