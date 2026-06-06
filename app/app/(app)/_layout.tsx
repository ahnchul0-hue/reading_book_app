import { Redirect, Stack } from 'expo-router';

import { useAuth } from '@/store/auth';

// 로그인 안 된 상태로 앱 영역 진입 시 로그인으로 보냄.
export default function AppLayout() {
  const token = useAuth((s) => s.token);
  if (!token) return <Redirect href="/(auth)/login" />;
  return (
    <Stack screenOptions={{ headerShown: true, headerTitleStyle: { fontSize: 16 } }}>
      <Stack.Screen name="library" options={{ title: '내 서재' }} />
      <Stack.Screen name="paste" options={{ title: '텍스트 읽기' }} />
      <Stack.Screen name="reader/[id]" options={{ title: '읽기' }} />
    </Stack>
  );
}
